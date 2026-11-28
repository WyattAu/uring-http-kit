//! sqlite-ffi — Rust-native FFI to SQLite's **internal B-tree cursor
//! API** on the UNMODIFIED amalgamation (vendored in csrc/).
//!
//! Ruling context (arjay, 2026-11-28): the benchmark's read path must
//! go through the SQLite library's own B-tree functions — reimplementing
//! the file format in Rust is not allowed. This crate binds those
//! internal functions directly (they are exported symbols of the
//! compiled amalgamation); a ~20-line C glue (`csrc/glue.c`) covers the
//! only two accesses that need C struct internals: the `Btree*` handle
//! in `sqlite3::aDb[i].pBt`, and descending `KeyInfo` flag setup.
//!
//! Record payload DECODING stays in Rust: the cursor hands us raw
//! record bytes, and field extraction reuses the Lean-validated
//! `record`/`varint` machinery from sqlite-btree (the CL-001a fast
//! path transfers).
//!
//! # Safety
//! All B-tree calls happen inside an open read transaction held by the
//! owning [`BtreeConn`]; cursors are allocated with
//! `sqlite3BtreeCursorSize` bytes, zeroed, and bound to the btree
//! handle. Writes go through SQL (rusqlite), never through raw cursors
//! here — the contract sqlite-btree's oracle validated, preserved.

#![allow(non_camel_case_types, non_snake_case)]

use std::ffi::CString;
use std::os::raw::{c_char, c_int};

pub type Pgno = u32;
pub type BtShared = [u8; 0];
pub type BtCursor = [u8; 0];
pub type Btree = [u8; 0];
pub type KeyInfo = [u8; 0];
pub type sqlite3 = [u8; 0];

pub const SQLITE_OPEN_READONLY: c_int = 0x00000001;
pub const SQLITE_OPEN_NOMUTEX: c_int = 0x00008000;

unsafe extern "C" {
    // public API
    pub fn sqlite3_open_v2(
        filename: *const c_char,
        pp_db: *mut *mut sqlite3,
        flags: c_int,
        vfs: *const c_char,
    ) -> c_int;
    pub fn sqlite3_errmsg(db: *mut sqlite3) -> *const c_char;
    pub fn sqlite3_close_v2(db: *mut sqlite3) -> c_int;

    // internal B-tree API (exported symbols of the amalgamation)
    pub fn sqlite3BtreeCursorSize() -> c_int;
    pub fn sqlite3BtreeCursorZero(cur: *mut BtCursor);
    pub fn sqlite3BtreeCursor(
        p: *mut Btree,
        i_table: Pgno,
        wr_flag: c_int,
        p_key_info: *mut KeyInfo,
        p_cur: *mut BtCursor,
    ) -> c_int;
    pub fn sqlite3BtreeBeginTrans(p: *mut Btree, wrflag: c_int, schema_cookie: *mut u32) -> c_int;
    pub fn sqlite3BtreeCommit(p: *mut Btree) -> c_int;
    pub fn sqlite3BtreeLast(p_cur: *mut BtCursor, p_res: *mut c_int) -> c_int;
    pub fn sqlite3BtreePrevious(p_cur: *mut BtCursor, p_res: *mut c_int) -> c_int;
    pub fn sqlite3BtreeFirst(p_cur: *mut BtCursor, p_res: *mut c_int) -> c_int;
    pub fn sqlite3BtreeNext(p_cur: *mut BtCursor, flags: c_int) -> c_int;
    pub fn sqlite3BtreeEof(p_cur: *mut BtCursor) -> c_int;
    pub fn sqlite3BtreePayloadSize(p_cur: *mut BtCursor) -> u32;
    pub fn sqlite3BtreePayload(
        p_cur: *mut BtCursor,
        offset: u32,
        amt: u32,
        p_buf: *mut u8,
    ) -> c_int;
}

unsafe extern "C" {
    // glue.c — struct-internals pokes
    pub fn sqlite3_ffi_btree(db: *mut sqlite3, i_db: c_int) -> *mut Btree;
    pub fn sqlite3_ffi_keyinfo_desc(db: *mut sqlite3, n_field: c_int) -> *mut KeyInfo;
}

/// An opened SQLite connection with its main-schema Btree handle.
pub struct BtreeConn {
    db: *mut sqlite3,
    pub btree: *mut Btree,
}

impl BtreeConn {
    /// Opens the database READ-ONLY, NOMUTEX (single-thread pass loop),
    /// extracts the main Btree handle via the glue.
    pub fn open_readonly(path: &str) -> Result<Self, String> {
        let cpath = CString::new(path).map_err(|_| "path contains NUL")?;
        let mut db: *mut sqlite3 = std::ptr::null_mut();
        let rc = unsafe {
            sqlite3_open_v2(
                cpath.as_ptr(),
                &mut db,
                SQLITE_OPEN_READONLY | SQLITE_OPEN_NOMUTEX,
                std::ptr::null(), // default unix VFS
            )
        };
        if rc != 0 {
            return Err(format!("sqlite3_open_v2 rc={rc}"));
        }
        let btree = unsafe { sqlite3_ffi_btree(db, 0) };
        if btree.is_null() {
            unsafe { sqlite3_close_v2(db) };
            return Err("btree handle extraction failed".into());
        }
        Ok(BtreeConn { db, btree })
    }
}

impl Drop for BtreeConn {
    fn drop(&mut self) {
        unsafe { sqlite3_close_v2(self.db) };
    }
}
