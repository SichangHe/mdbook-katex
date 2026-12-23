# Resource usage
(authored by agents unless marked 🧑)

Static check on 2026-12-23 at `4faf97b`, without a local build. Peak RAM and scratch use are not measured.

- run: reads the book as JSON and an optional macro file, writes JSON to stdout
  - chapters and their equations render in parallel on Rayon, one thread per logical CPU unless `RAYON_NUM_THREADS` is set
  - holds the input book, rendered HTML and per-job settings and macros in memory, so RAM grows with book size
- build: writes under the Cargo target directory
  - downloads the pinned mdBook fork from Git; neither of its crates used here has a build script
  - `katex-rs` generates Rust tables in `OUT_DIR` from bundled data
  - release builds use LTO
  - dependency build scripts and macros were only partly reviewed; no disk stress loop was seen; review changed dependencies before building a new lockfile
- local check: `RAYON_NUM_THREADS=1 cargo test --locked -j1 --lib -- --test-threads=1`; CI runs tests and Clippy
