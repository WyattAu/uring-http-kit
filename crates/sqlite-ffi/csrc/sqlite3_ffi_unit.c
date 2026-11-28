// sqlite3_ffi_unit.c — the UNMODIFIED amalgamation plus the tiny Rust
// glue (Btree* extraction + descending KeyInfo). One translation unit:
// the glue needs sqliteInt.h internals (db->aDb[].pBt, KeyInfo
// aSortFlags), which live inside sqlite3.c in the amalgamation build.
#include "sqlite3.c"

// Returns the Btree* for database slot iDb of an opened connection.
void *sqlite3_ffi_btree(sqlite3 *db, int iDb) {
    if (db == 0 || iDb < 0 || iDb >= db->nDb) return 0;
    return db->aDb[iDb].pBt;
}

// Allocates a fully-descending KeyInfo over nField fields.
KeyInfo *sqlite3_ffi_keyinfo_desc(sqlite3 *db, int nField) {
    KeyInfo *k = sqlite3KeyInfoAlloc(db, nField, 0);
    if (k == 0) return 0;
    for (int i = 0; i < nField; i++) {
        k->aSortFlags[i] = KEYINFO_ORDER_DESC;
    }
    return k;
}
