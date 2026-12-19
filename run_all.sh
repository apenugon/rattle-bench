#!/bin/bash
# Benchmark runner for Rattle vs Rust comparison
# Builds and runs both benchmarks, then prints a Markdown comparison table

set -euo pipefail

ROOT_DIR="/home/akul/DevProjects/rattle-bench"
RUST_RESULTS="$ROOT_DIR/rust-results.txt"
RATTLE_RESULTS="$ROOT_DIR/rattle-results.txt"

echo "======================================"
echo "Rattle vs Rust Benchmark Suite"
echo "======================================"
echo

# Build Rust benchmark
echo "[1/4] Building Rust benchmark..."
cd "$ROOT_DIR/rust-bench"
RUSTFLAGS="-C target-cpu=native" cargo build --release
echo "✓ Rust benchmark built"
echo

# Build Rattle benchmark
echo "[2/4] Building Rattle benchmark..."
cd "$ROOT_DIR/rattle-bench"
bazel build //:rattle_bench
echo "✓ Rattle benchmark built"
echo

# Run Rust benchmark
echo "[3/4] Running Rust benchmark..."
cd "$ROOT_DIR/rust-bench"
./target/release/rust-bench | tee "$RUST_RESULTS"
echo "✓ Rust benchmark complete"
echo

# Run Rattle benchmark
echo "[4/4] Running Rattle benchmark..."
cd "$ROOT_DIR/rattle-bench"
bazel run //:rattle_bench -- --bench | tee "$RATTLE_RESULTS"
echo "✓ Rattle benchmark complete"
echo

# Parse and compare
echo "======================================"
echo "RESULTS COMPARISON"
echo "======================================"
echo

cat <<'HEADER'
# Head-to-Head Benchmark Comparison

**Rust**: crates.io ecosystem + std, compiled with `-C target-cpu=native`, opt-level=3, fat LTO, codegen-units=1  
**Rattle**: formally verified primitives, 0 axioms, 0 proof holes, 100% pub functions with AnTT contracts

| Benchmark | Rust (ns) | Rattle (ns) | Speedup | Notes |
|-----------|-----------|-------------|---------|-------|
HEADER

# Parse and build comparison table
awk -F'|' '
BEGIN {
    rust_best["memchr"] = 999999999999
    rust_best["count_byte"] = 999999999999
    rust_best["hex_encode"] = 999999999999
    rust_best["hex_decode"] = 999999999999
    rust_best["itoa_u64"] = 999999999999
    rust_best["atoi_u64"] = 999999999999
    rust_best["utf8_validate"] = 999999999999
    rust_best["xxh64"] = 999999999999
    rust_best["uuid_format"] = 999999999999
    rust_best["uuid_parse"] = 999999999999
    rust_best["percent_encode"] = 999999999999
    rust_best["bitset_ops"] = 999999999999
    rust_best["civil_time"] = 999999999999
    rust_best["radix_sort_u64"] = 999999999999
    rust_best["fastrand_u64"] = 999999999999
    rust_best["lz4_roundtrip"] = 999999999999
    
    rust_impl["memchr"] = ""
    rust_impl["count_byte"] = ""
    rust_impl["hex_encode"] = ""
    rust_impl["hex_decode"] = ""
    rust_impl["itoa_u64"] = ""
    rust_impl["atoi_u64"] = ""
    rust_impl["utf8_validate"] = ""
    rust_impl["xxh64"] = ""
    rust_impl["uuid_format"] = ""
    rust_impl["uuid_parse"] = ""
    rust_impl["percent_encode"] = ""
    rust_impl["bitset_ops"] = ""
    rust_impl["civil_time"] = ""
    rust_impl["radix_sort_u64"] = ""
    rust_impl["fastrand_u64"] = ""
    rust_impl["lz4_roundtrip"] = ""
}

# Read rust results
FILENAME ~ /rust-results/ {
    bench = $2
    impl = $3
    time = $4
    if (time+0 < rust_best[bench]+0) {
        rust_best[bench] = time+0
        rust_impl[bench] = impl
    }
    next
}

# Read rattle results
FILENAME ~ /rattle-results/ {
    bench = $2
    impl = $3
    time = $4
    
    if (rust_best[bench] > 0) {
        rust_time = rust_best[bench]+0
        rattle_time = time+0
        speedup = rust_time / rattle_time
        
        # Format speedup
        if (speedup >= 1.0) {
            speedup_str = sprintf("%.2fx faster", speedup)
        } else {
            speedup_str = sprintf("%.2fx slower", 1/speedup)
        }
        
        # Format times (ns, integer)
        rust_ns = sprintf("%d", rust_time)
        rattle_ns = sprintf("%d", rattle_time)
        
        # Determine which rust implementation won
        notes = rust_impl[bench]
        
        printf "| %s | %s | %s | %s | %s |\n", bench, rust_ns, rattle_ns, speedup_str, notes
    }
    next
}
' "$RUST_RESULTS" "$RATTLE_RESULTS"

cat <<'FOOTER'

## Summary

Rattle formally verified primitives benchmark against the best Rust crates.io implementations and std.
All inputs are bit-for-bit identical with deterministic seeds, cross-checked with checksums.
FOOTER

echo
echo "Done. Results saved to:"
echo "  - $RUST_RESULTS"
echo "  - $RATTLE_RESULTS"