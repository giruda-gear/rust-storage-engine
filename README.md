### Page API Layers

```text
High-level page API
────────────────────
id()
key_count()
set_key_count()

        ↓ uses

Low-level byte API
────────────────────
read_u32()
write_u32()

        ↓ operates on

Raw storage
────────────────────
data: [u8; 4096]
```

---

### DAY 1 — Integer ↔ Bytes

```text
                  WRITE
42u32
  │
  │ to_le_bytes()
  ▼
[42, 0, 0, 0]              ← [u8; 4]
  │
  │ copy_from_slice()
  ▼
┌──────────────────────────────┐
│ 42 │ 0 │ 0 │ 0 │ 0 │ 0 ... │  Page
└──────────────────────────────┘

                  READ
┌──────────────────────────────┐
│ 42 │ 0 │ 0 │ 0 │ 0 │ 0 ... │  Page
└──────────────────────────────┘
  │
  │ [0..4]
  ▼
[42, 0, 0, 0]              ← &[u8]
  │
  │ try_into()
  ▼
[42, 0, 0, 0]              ← [u8; 4]
  │
  │ u32::from_le_bytes()
  ▼
42u32
```

**Rust Perspective**

`&[u8]` and `[u8; 4]` are different types, so `try_into()` is needed for the conversion.

**Storage Perspective**

There is no `u32` on disk. There are only bytes interpreted according to the byte layout we define.

---

### DAY 2 — PAGE HEADER

```text
offset
 0             4            8            12           16
 │             │            │             │            │
 ▼             ▼            ▼             ▼            ▼
┌─────────────┬─────────────┬─────────────┬─────────────┐
│ 2A 00 00 00 │ 01 00 00 00 │ 0A 00 00 00 │ 64 00 00 00 │
└─────────────┴─────────────┴─────────────┴─────────────┘
      42             1            10            100
    page ID      key count        key          value
```

---

### DAY 3 — Fixed-size Entries

```text
0           4           8                  16                 24
│           │           │                   │                  │
▼           ▼           ▼                   ▼                  ▼
┌───────────┬───────────┬─────────┬─────────┬─────────┬─────────┐
│ page id   │ key count │ key 10  │ val 100 │ key 20  │ val 200 │
└───────────┴───────────┴─────────┴─────────┴─────────┴─────────┘
                        └──── entry 0 ──────┘└──── entry 1 ─────┘
```

---

### DAY 4 — Key-Value Insert & Lookup

**usize**

same size as a pointer on the target architecture.
(32bit-OS: 4kb 64bit-OS: 8kb)

`let index = self.key_count() as usize;`

**Option<T>**

A value that may or may not exist.

`fn get(&self, key: u32) -> Option<u32>`

Some(0) → found, value = 0
None → not found

---

### DAY 5 — Sorted Entries & Binary Search

`find_insert_position()` — find where a new key belongs

`shift_right()` — move entries to make room

`insert()` — insert in sorted order. overwrite the existing `(key,value)`

`.rev()` — iterate in reverse order (1..3): 2->1

Search sorted entries by repeatedly dividing the search range in half.\
Time complexity: O(log n) instead of O(n).

### DAY 6 — Page Capacity

**Maximum capacity**: (Page size[4096] - Header[8]) / 8 = 511 entries

#### Capacity & Boundary Checks

- Check page capacity before inserting a new key.
- Update existing keys even when the page is full.
- Validate entry indexes before reading or writing.

`assert!()` — panics if the condition is false.

`usize` — used for indexes and sizes.

### DAY 7 — Disk-backed Pages

`as_bytes()` to expose page data as &[u8].

`Page::from_bytes()` to reconstruct a page.

Read saved page data using `fs::read()`.

Verified persistence across separate program runs.

### DAY 8 — Page Storage

**Rust Modules**

mod — declares modules.
use — imports modules and items.
pub — controls visibility between modules.
crate — refers to the crate root.

**Error Handling**

```rust
match storage.write_page(&page) {
    Ok(value) => value,
    Err(e) => return Err(e.into()),
}
```

`Result<T, E>` — is Rust's way of returning either success `(Ok(T))` or failure `(Err(E))`.

`?` operator — only works inside functions that return `Result` (or `Option`).

**Why this is better than unwrap()?**

`unwrap()` panics on error (crashing with a stack trace). 
With `?`, errors propagate up as normal values, so the caller decides what to do: handle, log, or exit cleanly.
