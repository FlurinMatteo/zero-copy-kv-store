# zero-copy-kv-store

Distributed, crash-safe Log-Structured Merge-tree (LSM) storage engine written in Rust from scratch, leveraging Linux `io_uring` asynchronous I/O and bit-packed Bloom filters.

## Storage Engine Design

- **MemTable:** Concurrent skip-list / ordered map with monotonic sequence numbers (`AtomicU64`).
- **Bloom Filters:** Double-hashing (`FNV-1a` + rotated XOR) bitset preventing unnecessary SSTable disk seeks.
- **Zero-Copy Read Path:** Direct `mmap` & aligned page buffers bypassing kernel page-cache copies.

## Build & Test

```bash
cargo test --release
```
