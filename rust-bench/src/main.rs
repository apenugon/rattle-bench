use std::hint::black_box;
use std::time::Instant;

fn main() {
    bench_memchr();
    bench_count_byte();
    bench_hex_encode();
    bench_hex_decode();
    bench_itoa_u64();
    bench_atoi_u64();
    bench_utf8_validate();
    bench_xxh64();
    bench_uuid_format();
    bench_uuid_parse();
    bench_percent_encode();
    bench_bitset_ops();
    bench_civil_time();
    bench_radix_sort_u64();
    bench_fastrand_u64();
    bench_lz4_roundtrip();
}

// 1. memchr
fn bench_memchr() {
    let mut buf = vec![0u8; 4_194_304];
    for i in 0..buf.len() {
        buf[i] = ((i.wrapping_mul(31).wrapping_add(17)) % 250) as u8;
    }
    buf[4_194_303] = 0xFF;

    let mut checksum_crate = 0u64;
    let mut checksum_std = 0u64;
    let mut best_crate_ns = u64::MAX;
    let mut best_std_ns = u64::MAX;

    for _ in 0..5 {
        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..200 {
            if let Some(idx) = memchr::memchr(0xFF, black_box(&buf)) {
                sum = sum.wrapping_add(idx as u64);
            }
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_crate_ns {
            best_crate_ns = elapsed_ns;
        }
        checksum_crate = sum;

        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..200 {
            if let Some(idx) = black_box(&buf).iter().position(|&b| b == 0xFF) {
                sum = sum.wrapping_add(idx as u64);
            }
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_std_ns {
            best_std_ns = elapsed_ns;
        }
        checksum_std = sum;
    }

    println!("BENCH|memchr|memchr_crate|{}|iters=200|{}", best_crate_ns, checksum_crate);
    println!("BENCH|memchr|rust_std|{}|iters=200|{}", best_std_ns, checksum_std);
}

// 2. count_byte
fn bench_count_byte() {
    let mut buf = vec![0u8; 4_194_304];
    for i in 0..buf.len() {
        buf[i] = if (i & 15) == 3 { b'a' } else { b'x' };
    }

    let mut checksum_crate = 0u64;
    let mut checksum_std = 0u64;
    let mut best_crate_ns = u64::MAX;
    let mut best_std_ns = u64::MAX;

    for _ in 0..5 {
        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..200 {
            sum = sum.wrapping_add(bytecount::count(black_box(&buf), b'a') as u64);
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_crate_ns {
            best_crate_ns = elapsed_ns;
        }
        checksum_crate = sum;

        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..200 {
            sum = sum.wrapping_add(black_box(&buf).iter().filter(|&&b| b == b'a').count() as u64);
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_std_ns {
            best_std_ns = elapsed_ns;
        }
        checksum_std = sum;
    }

    println!("BENCH|count_byte|bytecount_crate|{}|iters=200|{}", best_crate_ns, checksum_crate);
    println!("BENCH|count_byte|rust_std|{}|iters=200|{}", best_std_ns, checksum_std);
}

// 3. hex_encode
fn bench_hex_encode() {
    let src: Vec<u8> = (0..1_048_576u32).map(|i| ((i.wrapping_mul(131).wrapping_add(7)) & 0xFF) as u8).collect();
    let mut dst = vec![0u8; 2_097_152];

    let mut checksum_hex = 0u64;
    let mut checksum_faster = 0u64;
    let mut best_hex_ns = u64::MAX;
    let mut best_faster_ns = u64::MAX;

    for _ in 0..5 {
        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..200 {
            hex::encode_to_slice(black_box(&src), &mut dst).unwrap();
            sum = sum.wrapping_add(dst[0] as u64 + dst[1_048_576] as u64 + dst[2_097_151] as u64);
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_hex_ns {
            best_hex_ns = elapsed_ns;
        }
        checksum_hex = sum;

        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..200 {
            faster_hex::hex_encode(black_box(&src), &mut dst);
            sum = sum.wrapping_add(dst[0] as u64 + dst[1_048_576] as u64 + dst[2_097_151] as u64);
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_faster_ns {
            best_faster_ns = elapsed_ns;
        }
        checksum_faster = sum;
    }

    println!("BENCH|hex_encode|hex_crate|{}|iters=200|{}", best_hex_ns, checksum_hex);
    println!("BENCH|hex_encode|faster_hex_crate|{}|iters=200|{}", best_faster_ns, checksum_faster);
}

// 4. hex_decode
fn bench_hex_decode() {
    let src: Vec<u8> = (0..1_048_576u32).map(|i| ((i.wrapping_mul(131).wrapping_add(7)) & 0xFF) as u8).collect();
    let mut encoded = vec![0u8; 2_097_152];
    hex::encode_to_slice(&src, &mut encoded).unwrap();
    
    let mut out = vec![0u8; 1_048_576];

    let mut checksum_hex = 0u64;
    let mut checksum_faster = 0u64;
    let mut best_hex_ns = u64::MAX;
    let mut best_faster_ns = u64::MAX;

    for _ in 0..5 {
        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..200 {
            hex::decode_to_slice(black_box(&encoded), &mut out).unwrap();
            sum = sum.wrapping_add(out[0] as u64 + out[500_000] as u64 + out[1_048_575] as u64);
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_hex_ns {
            best_hex_ns = elapsed_ns;
        }
        checksum_hex = sum;

        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..200 {
            faster_hex::hex_decode(black_box(&encoded), &mut out);
            sum = sum.wrapping_add(out[0] as u64 + out[500_000] as u64 + out[1_048_575] as u64);
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_faster_ns {
            best_faster_ns = elapsed_ns;
        }
        checksum_faster = sum;
    }

    println!("BENCH|hex_decode|hex_crate|{}|iters=200|{}", best_hex_ns, checksum_hex);
    println!("BENCH|hex_decode|faster_hex_crate|{}|iters=200|{}", best_faster_ns, checksum_faster);
}

// 5. itoa_u64
fn bench_itoa_u64() {
    let mut x = 0x1234_5678_9abc_def0u64;
    let mut nums = Vec::with_capacity(200_000);
    for _ in 0..200_000 {
        nums.push(x);
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    }

    let mut checksum_itoa = 0u64;
    let mut checksum_std = 0u64;
    let mut best_itoa_ns = u64::MAX;
    let mut best_std_ns = u64::MAX;

    for _ in 0..5 {
        let start = Instant::now();
        let mut sum = 0u64;
        let mut buf = itoa::Buffer::new();
        for _ in 0..10 {
            for &v in black_box(&nums) {
                let s = buf.format(v);
                sum = sum.wrapping_add(s.len() as u64 + s.as_bytes()[s.len()-1] as u64);
            }
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_itoa_ns {
            best_itoa_ns = elapsed_ns;
        }
        checksum_itoa = sum;

        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..10 {
            for &v in black_box(&nums) {
                let mut bytes = [0u8; 32];
                use std::io::Write;
                let mut cursor = &mut bytes[..];
                write!(cursor, "{}", v).unwrap();
                let len = 32 - cursor.len();
                sum = sum.wrapping_add(len as u64 + bytes[len-1] as u64);
            }
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_std_ns {
            best_std_ns = elapsed_ns;
        }
        checksum_std = sum;
    }

    println!("BENCH|itoa_u64|itoa_crate|{}|iters=10|{}", best_itoa_ns, checksum_itoa);
    println!("BENCH|itoa_u64|rust_std|{}|iters=10|{}", best_std_ns, checksum_std);
}

// 6. atoi_u64
fn bench_atoi_u64() {
    let mut x = 0x1234_5678_9abc_def0u64;
    let mut nums = Vec::with_capacity(200_000);
    for _ in 0..200_000 {
        nums.push(x);
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    }

    let mut strings = Vec::new();
    let mut offsets = Vec::new();
    for &n in &nums {
        let s = n.to_string();
        offsets.push((strings.len(), strings.len() + s.len()));
        strings.extend_from_slice(s.as_bytes());
    }

    let mut checksum_atoi = 0u64;
    let mut checksum_std = 0u64;
    let mut best_atoi_ns = u64::MAX;
    let mut best_std_ns = u64::MAX;

    for _ in 0..5 {
        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..10 {
            for &(start_idx, end_idx) in black_box(&offsets) {
                let s = &strings[start_idx..end_idx];
                sum = sum.wrapping_add(atoi::atoi::<u64>(s).unwrap());
            }
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_atoi_ns {
            best_atoi_ns = elapsed_ns;
        }
        checksum_atoi = sum;

        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..10 {
            for &(start_idx, end_idx) in black_box(&offsets) {
                let s = &strings[start_idx..end_idx];
                sum = sum.wrapping_add(std::str::from_utf8(s).unwrap().parse::<u64>().unwrap());
            }
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_std_ns {
            best_std_ns = elapsed_ns;
        }
        checksum_std = sum;
    }

    println!("BENCH|atoi_u64|atoi_crate|{}|iters=10|{}", best_atoi_ns, checksum_atoi);
    println!("BENCH|atoi_u64|rust_std|{}|iters=10|{}", best_std_ns, checksum_std);
}

// 7. utf8_validate
fn bench_utf8_validate() {
    let mut buf = vec![0u8; 4_194_304];
    for i in 0..buf.len() {
        buf[i] = 32 + ((i.wrapping_mul(29).wrapping_add(5)) % 95) as u8;
    }

    let mut checksum_simdutf8 = 0u64;
    let mut checksum_std = 0u64;
    let mut best_simdutf8_ns = u64::MAX;
    let mut best_std_ns = u64::MAX;

    for _ in 0..5 {
        let start = Instant::now();
        let mut count = 0u64;
        for _ in 0..200 {
            if simdutf8::basic::from_utf8(black_box(&buf)).is_ok() {
                count = count.wrapping_add(1);
            }
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_simdutf8_ns {
            best_simdutf8_ns = elapsed_ns;
        }
        checksum_simdutf8 = count;

        let start = Instant::now();
        let mut count = 0u64;
        for _ in 0..200 {
            if std::str::from_utf8(black_box(&buf)).is_ok() {
                count = count.wrapping_add(1);
            }
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_std_ns {
            best_std_ns = elapsed_ns;
        }
        checksum_std = count;
    }

    println!("BENCH|utf8_validate|simdutf8_crate|{}|iters=200|{}", best_simdutf8_ns, checksum_simdutf8);
    println!("BENCH|utf8_validate|rust_std|{}|iters=200|{}", best_std_ns, checksum_std);
}

// 8. xxh64
fn bench_xxh64() {
    use rustc_hash::FxHasher;
    use std::hash::Hasher;

    let mut buf = vec![0u8; 4_194_304];
    for i in 0..buf.len() {
        buf[i] = ((i.wrapping_mul(131).wrapping_add(7)) & 0xFF) as u8;
    }

    let mut checksum_xxh = 0u64;
    let mut checksum_fxh = 0u64;
    let mut checksum_fnv = 0u64;
    let mut best_xxh_ns = u64::MAX;
    let mut best_fxh_ns = u64::MAX;
    let mut best_fnv_ns = u64::MAX;

    for _ in 0..5 {
        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..200 {
            sum = sum.wrapping_add(xxhash_rust::xxh64::xxh64(black_box(&buf), 0));
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_xxh_ns {
            best_xxh_ns = elapsed_ns;
        }
        checksum_xxh = sum;

        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..200 {
            let mut h = FxHasher::default();
            h.write(black_box(&buf));
            sum = sum.wrapping_add(h.finish());
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_fxh_ns {
            best_fxh_ns = elapsed_ns;
        }
        checksum_fxh = sum;

        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..200 {
            let mut h = fnv::FnvHasher::default();
            h.write(black_box(&buf));
            sum = sum.wrapping_add(h.finish());
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_fnv_ns {
            best_fnv_ns = elapsed_ns;
        }
        checksum_fnv = sum;
    }

    println!("BENCH|xxh64|xxhash_rust_crate|{}|iters=200|{}", best_xxh_ns, checksum_xxh);
    println!("BENCH|xxh64|rustc_hash_crate|{}|iters=200|{}", best_fxh_ns, checksum_fxh);
    println!("BENCH|xxh64|fnv_crate|{}|iters=200|{}", best_fnv_ns, checksum_fnv);
}

// 9. uuid_format
fn bench_uuid_format() {
    let mut x = 0x9e37_79b9_7f4a_7c15u64;
    let mut uuids: Vec<[u8; 16]> = Vec::with_capacity(200_000);
    for _ in 0..200_000 {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let hi = x;
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let lo = x;
        let mut b = [0u8; 16];
        b[..8].copy_from_slice(&lo.to_le_bytes());
        b[8..].copy_from_slice(&hi.to_le_bytes());
        uuids.push(b);
    }

    let mut checksum = 0u64;
    let mut best_ns = u64::MAX;

    for _ in 0..5 {
        let start = Instant::now();
        let mut sum = 0u64;
        let mut out = [0u8; 36];
        for _ in 0..10 {
            for &bytes in black_box(&uuids) {
                let s = uuid::Uuid::from_bytes(bytes).hyphenated().encode_lower(&mut out);
                let sb = black_box(s.as_bytes());
                sum = sum.wrapping_add(sb[0] as u64 + sb[8] as u64 + sb[35] as u64);
            }
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_ns {
            best_ns = elapsed_ns;
        }
        checksum = sum;
    }

    println!("BENCH|uuid_format|uuid_crate|{}|iters=10|{}", best_ns, checksum);
}

// 10. uuid_parse
fn bench_uuid_parse() {
    let mut x = 0x9e37_79b9_7f4a_7c15u64;
    let mut strings: Vec<String> = Vec::with_capacity(200_000);
    let mut buf = [0u8; 36];
    for _ in 0..200_000 {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let hi = x;
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let lo = x;
        let mut b = [0u8; 16];
        b[..8].copy_from_slice(&lo.to_le_bytes());
        b[8..].copy_from_slice(&hi.to_le_bytes());
        let s = uuid::Uuid::from_bytes(b).hyphenated().encode_lower(&mut buf);
        strings.push(s.to_owned());
    }

    let mut checksum = 0u64;
    let mut best_ns = u64::MAX;

    for _ in 0..5 {
        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..10 {
            for s in black_box(&strings) {
                let u = uuid::Uuid::parse_str(s).unwrap();
                sum = sum.wrapping_add(u.as_bytes()[0] as u64 + u.as_bytes()[15] as u64);
            }
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_ns {
            best_ns = elapsed_ns;
        }
        checksum = sum;
    }

    println!("BENCH|uuid_parse|uuid_crate|{}|iters=10|{}", best_ns, checksum);
}

// 11. percent_encode
fn bench_percent_encode() {
    use percent_encoding::utf8_percent_encode;

    let mut buf = vec![0u8; 1_048_576];
    for i in 0..buf.len() {
        buf[i] = match i % 25 {
            0 => b' ',
            13 => b'/',
            _ => b'a' + (i % 26) as u8,
        };
    }
    let input = String::from_utf8(buf).unwrap();

    const UNRESERVED: percent_encoding::AsciiSet = percent_encoding::NON_ALPHANUMERIC
        .remove(b'-')
        .remove(b'_')
        .remove(b'.')
        .remove(b'~');

    let mut checksum = 0u64;
    let mut best_ns = u64::MAX;
    let mut out = String::with_capacity(2_000_000);

    for _ in 0..5 {
        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..100 {
            out.clear();
            out.extend(utf8_percent_encode(&input, &UNRESERVED));
            sum = sum.wrapping_add(out.len() as u64 + out.as_bytes()[0] as u64 + out.as_bytes()[out.len()-1] as u64);
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_ns {
            best_ns = elapsed_ns;
        }
        checksum = sum;
    }

    println!("BENCH|percent_encode|percent_encoding_crate|{}|iters=100|{}", best_ns, checksum);
}

// 12. bitset_ops
fn bench_bitset_ops() {
    use fixedbitset::FixedBitSet;

    let mut a = FixedBitSet::with_capacity(262_144);
    let mut b = FixedBitSet::with_capacity(262_144);

    for i in 0..262_144usize {
        if ((i.wrapping_mul(7) + 3) % 5) == 0 {
            a.insert(i);
        }
        if ((i.wrapping_mul(11) + 1) % 7) == 0 {
            b.insert(i);
        }
    }

    let mut checksum = 0u64;
    let mut best_ns = u64::MAX;
    let mut tmp = a.clone();

    for _ in 0..5 {
        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..5_000 {
            tmp.clone_from(&a);
            tmp.union_with(&b);
            tmp.intersect_with(&a);
            sum = sum.wrapping_add(tmp.count_ones(..) as u64);
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_ns {
            best_ns = elapsed_ns;
        }
        checksum = sum;
    }

    println!("BENCH|bitset_ops|fixedbitset_crate|{}|iters=5000|{}", best_ns, checksum);
}

// 13. civil_time
fn bench_civil_time() {
    use chrono::{DateTime, Datelike, NaiveDate, Timelike, Utc};

    let timestamps: Vec<i64> = (0..500_000).map(|i| i as i64 * 4000).collect();

    let mut checksum = 0u64;
    let mut best_ns = u64::MAX;

    for _ in 0..5 {
        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..10 {
            for &ts in black_box(&timestamps) {
                let dt: DateTime<Utc> = DateTime::from_timestamp(ts, 0).unwrap();
                let year = dt.year();
                let month = dt.month();
                let day = dt.day();
                let hour = dt.hour();
                let min = dt.minute();
                let sec = dt.second();
                let naive = NaiveDate::from_ymd_opt(year, month, day).unwrap().and_hms_opt(hour, min, sec).unwrap();
                let rt = naive.and_utc().timestamp();
                sum = sum.wrapping_add((year as i64 + month as i64 + day as i64 + hour as i64 + min as i64 + sec as i64 + rt) as u64);
            }
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_ns {
            best_ns = elapsed_ns;
        }
        checksum = sum;
    }

    println!("BENCH|civil_time|chrono_crate|{}|iters=10|{}", best_ns, checksum);
}

// 14. radix_sort_u64
fn bench_radix_sort_u64() {
    let mut x = 0xdead_beef_cafe_babeu64;
    let mut base = Vec::with_capacity(250_000);
    for _ in 0..250_000 {
        base.push(x);
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    }

    let mut checksum_unstable = 0u64;
    let mut checksum_stable = 0u64;
    let mut best_unstable_ns = u64::MAX;
    let mut best_stable_ns = u64::MAX;

    for _ in 0..5 {
        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..20 {
            let mut v = black_box(&base).clone();
            v.sort_unstable();
            sum = sum.wrapping_add(v[0] ^ v[125_000] ^ v[249_999]);
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_unstable_ns {
            best_unstable_ns = elapsed_ns;
        }
        checksum_unstable = sum;

        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..20 {
            let mut v = black_box(&base).clone();
            v.sort();
            sum = sum.wrapping_add(v[0] ^ v[125_000] ^ v[249_999]);
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_stable_ns {
            best_stable_ns = elapsed_ns;
        }
        checksum_stable = sum;
    }

    println!("BENCH|radix_sort_u64|rust_std_unstable|{}|iters=20|{}", best_unstable_ns, checksum_unstable);
    println!("BENCH|radix_sort_u64|rust_std_stable|{}|iters=20|{}", best_stable_ns, checksum_stable);
}

// 15. fastrand_u64
fn bench_fastrand_u64() {
    let mut checksum = 0u64;
    let mut best_ns = u64::MAX;

    for _ in 0..5 {
        let start = Instant::now();
        let mut xor_val = 0u64;
        for _ in 0..5 {
            let mut rng = fastrand::Rng::with_seed(black_box(0x1234_5678_9abc_def0));
            for _ in 0..10_000_000 {
                xor_val ^= rng.u64(..);
            }
            for _ in 0..10_000_000 {
                xor_val ^= rng.u64(0..1000);
            }
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_ns {
            best_ns = elapsed_ns;
        }
        checksum = xor_val;
    }

    println!("BENCH|fastrand_u64|fastrand_crate|{}|iters=5|{}", best_ns, checksum);
}

// 16. lz4_roundtrip
fn bench_lz4_roundtrip() {
    let line_template = "2026-12-19T10:00:00Z INFO req=NNNNN status=200 path=/api/v1/seeds/memchr us=42\n";
    let mut buf = Vec::with_capacity(262_144);
    let mut line_idx = 0;
    
    while buf.len() < 262_144 {
        let line = line_template.replace("NNNNN", &format!("{:05}", line_idx));
        buf.extend_from_slice(line.as_bytes());
        line_idx += 1;
    }
    buf.truncate(262_144);

    let mut compressed = vec![0u8; 524_288];
    let mut decompressed = vec![0u8; 262_144];
    let mut checksum = 0u64;
    let mut best_compress_ns = u64::MAX;
    let mut best_decompress_ns = u64::MAX;

    let precomp_len = lz4_flex::compress_into(&buf, &mut compressed).unwrap();
    let precomp = compressed[..precomp_len].to_vec();
    let mut dec_checksum = 0u64;

    for _ in 0..5 {
        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..200 {
            let comp_len = lz4_flex::compress_into(black_box(&buf), &mut compressed).unwrap();
            sum = sum.wrapping_add(comp_len as u64);
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_compress_ns {
            best_compress_ns = elapsed_ns;
        }
        checksum = sum;

        let start = Instant::now();
        let mut dsum = 0u64;
        for _ in 0..200 {
            let dec_len = lz4_flex::decompress_into(black_box(&precomp), &mut decompressed).unwrap();
            dsum = dsum.wrapping_add(dec_len as u64 + decompressed[0] as u64 + decompressed[262_143] as u64);
        }
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        if elapsed_ns < best_decompress_ns {
            best_decompress_ns = elapsed_ns;
        }
        dec_checksum = dsum;
    }

    assert_eq!(decompressed, buf);
    println!("BENCH|lz4_roundtrip|lz4_compress|{}|iters=200|{}", best_compress_ns, checksum);
    println!("BENCH|lz4_roundtrip|lz4_decompress|{}|iters=200|{}", best_decompress_ns, dec_checksum);
}