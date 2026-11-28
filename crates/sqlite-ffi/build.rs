//! build.rs — compiles the UNMODIFIED SQLite amalgamation (vendored from
//! libsqlite3-sys 0.30.1, the same source rusqlite's bundled feature
//! uses) plus a ~20-line glue file for the two struct-internals pokes
//! Rust cannot do (Btree* extraction, descending KeyInfo flags).
//!
//! Rule-2 compliance (arjay ruling 2026-11-28): reads go through
//! SQLite's OWN B-tree cursor API — the amalgamation is unmodified and
//! this build does not reimplement its file-format engine.

fn main() {
    let mut build = cc::Build::new();
    build
        .file("csrc/sqlite3_ffi_unit.c")
        .include("csrc")
        .flag_if_supported("-DSQLITE_THREADSAFE=1")
        .flag_if_supported("-DSQLITE_ENABLE_FTS5=0")
        .flag_if_supported("-DSQLITE_OMIT_LOAD_EXTENSION")
        .flag_if_supported("-DSQLITE_DEFAULT_WAL_SYNCHRONOUS=1")
        .flag_if_supported("-DSQLITE_LIKE_DOESNT_MATCH_BLOBS")
        .flag_if_supported("-DSQLITE_MAX_EXPR_DEPTH=0")
        .flag_if_supported("-O2")
        .warnings(false);
    build.compile("sqlite3_ffi");

    println!("cargo:rerun-if-changed=csrc/sqlite3_ffi_unit.c");
    println!("cargo:rerun-if-changed=csrc/glue.c");
    println!("cargo:rerun-if-changed=csrc/sqlite3.h");
}
