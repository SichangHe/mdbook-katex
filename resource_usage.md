# Resource usage
(authored by agents unless marked 🧑)

Static review on 2026-12-20 at `5c06be4611c505628b955b659430d020740763a5`. Peak RAM and scratch use are unknown. Rust compilation writes dependencies, intermediate objects and linked binaries under the Cargo target directory.

The preprocessor reads the book as JSON, optionally reads a macro file and writes JSON to stdout. Both chapter passes use Rayon. Rendering many equations can occupy all workers. The book, rendered HTML and per-worker state coexist in memory. The tests exercise escaping, scanning and rendering.

The lockfile pins Rayon 1.11.0, katex-rs 0.3.0 and the mdBook core and preprocessor fork at 077b24fc. Reviewed the registry manifests and scanned build and macro entry points. The fork has no build script in either package. KaTeX generates four Rust tables in OUT_DIR from bundled data. Compiler probes create and remove private output directories. Serde, thiserror and rustversion generate small source files. No disk stress loop was apparent. The scan does not cover every macro expansion.

CI runs cargo test and cargo clippy. For a local check use `RAYON_NUM_THREADS=1 cargo test --locked -j1 --lib -- --test-threads=1`. Recheck changed dependencies before testing a new lockfile.
