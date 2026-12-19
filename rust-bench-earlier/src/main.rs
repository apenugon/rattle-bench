use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use std::hint::black_box;
use std::time::Instant;

fn main() {
    // base64_encode
    {
        let len = 1_048_576usize;
        let mut src = vec![0u8; len];
        for i in 0..len {
            src[i] = ((i.wrapping_mul(131).wrapping_add(7)) & 0xFF) as u8;
        }
        let mut best_ns = u64::MAX;
        for _ in 0..5 {
            let iters = 100;
            let start = Instant::now();
            let mut checksum = 0u64;
            for _ in 0..iters {
                let s = STANDARD.encode(black_box(&src));
                checksum = checksum.wrapping_add(
                    s.len() as u64 + s.as_bytes()[0] as u64 + s.as_bytes()[s.len()-1] as u64
                );
            }
            let elapsed = start.elapsed().as_nanos() as u64;
            if elapsed < best_ns { best_ns = elapsed; }
            println!("BENCH|base64_encode|base64|{}|iters=100|{}", best_ns, checksum);
        }
    }

    // base64_decode
    {
        let len = 1_048_576usize;
        let mut src = vec![0u8; len];
        for i in 0..len {
            src[i] = ((i.wrapping_mul(131).wrapping_add(7)) & 0xFF) as u8;
        }
        let encoded = STANDARD.encode(&src);
        let mut best_ns = u64::MAX;
        for _ in 0..5 {
            let iters = 100;
            let start = Instant::now();
            let mut checksum = 0u64;
            for _ in 0..iters {
                let v = STANDARD.decode(black_box(&encoded)).unwrap();
                checksum = checksum.wrapping_add(
                    v.len() as u64 + v[0] as u64 + v[v.len()-1] as u64
                );
            }
            let elapsed = start.elapsed().as_nanos() as u64;
            if elapsed < best_ns { best_ns = elapsed; }
            println!("BENCH|base64_decode|base64|{}|iters=100|{}", best_ns, checksum);
        }
    }

    // crc32
    {
        let len = 4_194_304usize;
        let mut buf = vec![0u8; len];
        for i in 0..len {
            buf[i] = ((i.wrapping_mul(131).wrapping_add(7)) & 0xFF) as u8;
        }
        let mut best_ns = u64::MAX;
        for _ in 0..5 {
            let iters = 200;
            let start = Instant::now();
            let mut checksum = 0u64;
            for _ in 0..iters {
                let h = crc32fast::hash(black_box(&buf));
                checksum = checksum.wrapping_add(h as u64);
            }
            let elapsed = start.elapsed().as_nanos() as u64;
            if elapsed < best_ns { best_ns = elapsed; }
            println!("BENCH|crc32|crc32fast|{}|iters=200|{}", best_ns, checksum);
        }
    }

    // sha256
    {
        use sha2::{Sha256, Digest};
        let len = 1_048_576usize;
        let mut buf = vec![0u8; len];
        for i in 0..len {
            buf[i] = ((i.wrapping_mul(131).wrapping_add(7)) & 0xFF) as u8;
        }
        let mut best_ns = u64::MAX;
        for _ in 0..5 {
            let iters = 50;
            let start = Instant::now();
            let mut checksum = 0u64;
            for _ in 0..iters {
                let d = Sha256::digest(black_box(&buf));
                checksum = checksum.wrapping_add(u64::from_be_bytes(d[0..8].try_into().unwrap()));
            }
            let elapsed = start.elapsed().as_nanos() as u64;
            if elapsed < best_ns { best_ns = elapsed; }
            println!("BENCH|sha256|sha2|{}|iters=50|{}", best_ns, checksum);
        }
    }

    // sha384
    {
        use sha2::{Sha384, Digest};
        let len = 1_048_576usize;
        let mut buf = vec![0u8; len];
        for i in 0..len {
            buf[i] = ((i.wrapping_mul(131).wrapping_add(7)) & 0xFF) as u8;
        }
        let mut best_ns = u64::MAX;
        for _ in 0..5 {
            let iters = 50;
            let start = Instant::now();
            let mut checksum = 0u64;
            for _ in 0..iters {
                let d = Sha384::digest(black_box(&buf));
                checksum = checksum.wrapping_add(u64::from_be_bytes(d[0..8].try_into().unwrap()));
            }
            let elapsed = start.elapsed().as_nanos() as u64;
            if elapsed < best_ns { best_ns = elapsed; }
            println!("BENCH|sha384|sha2|{}|iters=50|{}", best_ns, checksum);
        }
    }

    // hmac_sha256
    {
        use sha2::Sha256;
        use hmac::{Hmac, Mac};
        let len = 1_048_576usize;
        let mut buf = vec![0u8; len];
        for i in 0..len {
            buf[i] = ((i.wrapping_mul(131).wrapping_add(7)) & 0xFF) as u8;
        }
        let key = [0x0bu8; 32];
        let mut best_ns = u64::MAX;
        for _ in 0..5 {
            let iters = 50;
            let start = Instant::now();
            let mut checksum = 0u64;
            for _ in 0..iters {
                let mut mac = Hmac::<Sha256>::new_from_slice(&key).unwrap();
                mac.update(black_box(&buf));
                let tag = mac.finalize().into_bytes();
                checksum = checksum.wrapping_add(u64::from_be_bytes(tag[0..8].try_into().unwrap()));
            }
            let elapsed = start.elapsed().as_nanos() as u64;
            if elapsed < best_ns { best_ns = elapsed; }
            println!("BENCH|hmac_sha256|hmac|{}|iters=50|{}", best_ns, checksum);
        }
    }

    // chacha20poly1305_seal
    let ct = {
        use chacha20poly1305::aead::{Aead, Payload};
        use chacha20poly1305::{ChaCha20Poly1305, KeyInit};
        let key = [0x42u8; 32];
        let nonce = [0x07u8; 12];
        let aad = b"maraca.dev-tls13-aad";
        let len = 65_536usize;
        let mut pt = vec![0u8; len];
        for i in 0..len {
            pt[i] = ((i * 73 + 19) & 0xFF) as u8;
        }
        let cipher = ChaCha20Poly1305::new_from_slice(&key).unwrap();
        let mut best_ns = u64::MAX;
        let mut ct_out: Vec<u8> = Vec::new();
        for _ in 0..5 {
            let iters = 500;
            let start = Instant::now();
            let mut checksum = 0u64;
            for _ in 0..iters {
                let ct = cipher.encrypt(
                    &nonce.into(),
                    Payload { msg: black_box(&pt), aad }
                ).unwrap();
                ct_out = ct;
                checksum = checksum.wrapping_add(
                    ct_out.len() as u64 + ct_out[0] as u64 + ct_out[ct_out.len()-1] as u64
                );
            }
            let elapsed = start.elapsed().as_nanos() as u64;
            if elapsed < best_ns { best_ns = elapsed; }
            println!("BENCH|chacha20poly1305_seal|chacha20poly1305|{}|iters=500|{}", best_ns, checksum);
        }
        ct_out
    };

    // chacha20poly1305_open
    {
        use chacha20poly1305::aead::{Aead, Payload};
        use chacha20poly1305::{ChaCha20Poly1305, KeyInit};
        let key = [0x42u8; 32];
        let nonce = [0x07u8; 12];
        let aad = b"maraca.dev-tls13-aad";
        let cipher = ChaCha20Poly1305::new_from_slice(&key).unwrap();
        let mut best_ns = u64::MAX;
        for _ in 0..5 {
            let iters = 500;
            let start = Instant::now();
            let mut checksum = 0u64;
            for _ in 0..iters {
                let pt = cipher.decrypt(
                    &nonce.into(),
                    Payload { msg: black_box(&ct), aad }
                ).unwrap();
                checksum = checksum.wrapping_add(
                    pt.len() as u64 + pt[0] as u64 + pt[pt.len()-1] as u64
                );
            }
            let elapsed = start.elapsed().as_nanos() as u64;
            if elapsed < best_ns { best_ns = elapsed; }
            println!("BENCH|chacha20poly1305_open|chacha20poly1305|{}|iters=500|{}", best_ns, checksum);
        }
    }

    // x25519
    {
        let mut best_ns = u64::MAX;
        for _ in 0..5 {
            let iters = 2_000;
            let start = Instant::now();
            let mut checksum = 0u64;
            for _ in 0..iters {
                let sk: [u8; 32] = {
                    let mut s = [0u8; 32];
                    for i in 0..32 {
                        s[i] = ((i * 37 + 11) & 0xFF) as u8;
                    }
                    s
                };
                let pk: [u8; 32] = {
                    let mut p = [0u8; 32];
                    p[0] = 9;
                    p
                };
                let out = x25519_dalek::x25519(black_box(sk), black_box(pk));
                checksum = checksum.wrapping_add(u64::from_le_bytes(out[0..8].try_into().unwrap()));
            }
            let elapsed = start.elapsed().as_nanos() as u64;
            if elapsed < best_ns { best_ns = elapsed; }
            println!("BENCH|x25519|x25519-dalek|{}|iters=2000|{}", best_ns, checksum);
        }
    }

    // json_parse
    {
        let mut json_str = String::from("[");
        for i in 0..500 {
            if i > 0 { json_str.push(','); }
            json_str.push_str(&format!(
                r#"{{"id":{},"name":"seed_{:04}","verified":{},"axioms":{},"downloads":{}}}"#,
                i,
                i,
                i % 2 == 0,
                0,
                1000 + i * 7
            ));
        }
        json_str.push(']');
        let mut best_ns = u64::MAX;
        for _ in 0..5 {
            let iters = 200;
            let start = Instant::now();
            let mut checksum = 0u64;
            for _ in 0..iters {
                let v: serde_json::Value = serde_json::from_str(black_box(&json_str)).unwrap();
                checksum = checksum.wrapping_add(v.as_array().unwrap().len() as u64);
            }
            let elapsed = start.elapsed().as_nanos() as u64;
            if elapsed < best_ns { best_ns = elapsed; }
            println!("BENCH|json_parse|serde_json|{}|iters=200|{}", best_ns, checksum);
        }
    }

    // toml_parse
    {
        let mut toml_str = String::new();
        for s in 0..100 {
            toml_str.push_str(&format!("[seed_{:03}]\n", s));
            toml_str.push_str(&format!("name = \"seed_{:03}\"\n", s));
            toml_str.push_str("version = \"0.1.0\"\n");
            toml_str.push_str("verified = true\n");
            toml_str.push_str("axioms = 0\n");
        }
        let mut best_ns = u64::MAX;
        for _ in 0..5 {
            let iters = 200;
            let start = Instant::now();
            let mut checksum = 0u64;
            for _ in 0..iters {
                let v: toml::Value = toml::from_str(black_box(&toml_str)).unwrap();
                let tbl = v.as_table().unwrap();
                checksum = checksum.wrapping_add(tbl.len() as u64);
            }
            let elapsed = start.elapsed().as_nanos() as u64;
            if elapsed < best_ns { best_ns = elapsed; }
            println!("BENCH|toml_parse|toml|{}|iters=200|{}", best_ns, checksum);
        }
    }

    // semver_parse
    {
        let mut strings: Vec<String> = Vec::with_capacity(50_000);
        for i in 0..50_000 {
            strings.push(format!("{}.{}.{}", i % 20, (i / 20) % 50, i % 100));
        }
        let mut best_ns = u64::MAX;
        for _ in 0..5 {
            let iters = 10;
            let start = Instant::now();
            let mut checksum = 0u64;
            for _ in 0..iters {
                for s in &strings {
                    let v = semver::Version::parse(black_box(s)).unwrap();
                    checksum = checksum.wrapping_add(v.major + v.minor + v.patch);
                }
            }
            let elapsed = start.elapsed().as_nanos() as u64;
            if elapsed < best_ns { best_ns = elapsed; }
            println!("BENCH|semver_parse|semver|{}|iters=10|{}", best_ns, checksum);
        }
    }

    // http_parse
    {
        let req = concat!(
            "GET /api/v1/seeds/memchr/0.1.0/download HTTP/1.1\r\n",
            "Host: maraca.dev\r\n",
            "User-Agent: maraca-cli/0.1.0\r\n",
            "Accept: application/octet-stream\r\n",
            "Accept-Encoding: gzip\r\n",
            "Connection: keep-alive\r\n",
            "X-Request-Id: 550e8400-e29b-41d4-a716-446655440000\r\n",
            "Authorization: Bearer test-token-123456\r\n",
            "\r\n"
        );
        let mut best_ns = u64::MAX;
        for _ in 0..5 {
            let iters = 500_000;
            let start = Instant::now();
            let mut checksum = 0u64;
            for _ in 0..iters {
                let mut headers = [httparse::EMPTY_HEADER; 16];
                let mut r = httparse::Request::new(&mut headers);
                let _ = r.parse(black_box(req.as_bytes()));
                checksum = checksum.wrapping_add(r.headers.len() as u64);
                if let Some(path) = r.path {
                    checksum = checksum.wrapping_add(path.len() as u64);
                }
            }
            let elapsed = start.elapsed().as_nanos() as u64;
            if elapsed < best_ns { best_ns = elapsed; }
            println!("BENCH|http_parse|httparse|{}|iters=500000|{}", best_ns, checksum);
        }
    }

    // gzip_decompress
    {
        use std::io::{Read, Write};
        let log_line = "2026-12-19T10:00:00Z INFO req=NNNNN status=200 path=/api/v1/seeds/memchr us=42\n";
        let mut payload = Vec::with_capacity(65_536);
        while payload.len() < 65_536 {
            for &b in log_line.as_bytes() {
                if payload.len() >= 65_536 { break; }
                payload.push(b);
            }
        }
        let mut gz: Vec<u8> = Vec::new();
        {
            let mut enc = flate2::write::GzEncoder::new(&mut gz, flate2::Compression::default());
            enc.write_all(&payload).unwrap();
            enc.finish().unwrap();
        }
        let mut best_ns = u64::MAX;
        for _ in 0..5 {
            let iters = 200;
            let start = Instant::now();
            let mut checksum = 0u64;
            for _ in 0..iters {
                let mut out = Vec::new();
                flate2::read::GzDecoder::new(black_box(gz.as_slice())).read_to_end(&mut out).unwrap();
                checksum = checksum.wrapping_add(
                    out.len() as u64 + out[0] as u64 + out[out.len()-1] as u64
                );
            }
            let elapsed = start.elapsed().as_nanos() as u64;
            if elapsed < best_ns { best_ns = elapsed; }
            println!("BENCH|gzip_decompress|flate2|{}|iters=200|{}", best_ns, checksum);
        }
    }
}