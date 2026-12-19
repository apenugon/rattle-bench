use std::hint::black_box;
use std::time::Instant;

fn main() {
    bench_crc32c();
    bench_net_checksum();
    bench_net_parse_packet();
    bench_elf_parse();
    bench_buddy_alloc();
    bench_slab_pool();
    bench_page_table();
    bench_acpi_checksum();
}

fn bench_crc32c() {
    let mut buf = vec![0u8; 4 * 1024 * 1024];
    for i in 0..buf.len() {
        buf[i] = ((i as u64 * 131 + 7) & 0xFF) as u8;
    }

    let iters = 200;
    let mut best_ns = u64::MAX;
    let mut best_checksum = 0u64;

    for _ in 0..5 {
        let start = Instant::now();
        let mut checksum = 0u64;
        for _ in 0..iters {
            checksum += crc32c::crc32c(black_box(&buf)) as u64;
        }
        let elapsed = start.elapsed().as_nanos() as u64;

        if elapsed < best_ns {
            best_ns = elapsed;
            best_checksum = checksum;
        }
    }

    println!("BENCH|crc32c|crc32c|{}|iters={}|{}", best_ns, iters, best_checksum);
}

fn bench_net_checksum() {
    let buf = vec![0u8; 65536];
    let buf: Vec<u8> = (0..buf.len()).map(|i| ((i as u64 * 131 + 7) & 0xFF) as u8).collect();

    let iters = 2000;
    let mut best_ns = u64::MAX;
    let mut best_checksum = 0u64;

    for _ in 0..5 {
        let start = Instant::now();
        let mut checksum = 0u64;
        for _ in 0..iters {
            let csum = !etherparse::checksum::Sum16BitWords::new()
                .add_slice(black_box(&buf))
                .ones_complement();
            checksum += csum as u64;
        }
        let elapsed = start.elapsed().as_nanos() as u64;

        if elapsed < best_ns {
            best_ns = elapsed;
            best_checksum = checksum;
        }
    }

    println!("BENCH|net_checksum|etherparse|{}|iters={}|{}", best_ns, iters, best_checksum);
}

fn bench_net_parse_packet() {
    let mut pkt = vec![0u8; 64];

    // Ethernet II header (14 bytes): pkt[12]=0x08, pkt[13]=0x00 (IPv4)
    pkt[12] = 0x08;
    pkt[13] = 0x00;

    // IPv4 header (20 bytes starting at pkt[14])
    pkt[14] = 0x45; // version=4, IHL=5
    pkt[16] = 0;    // TOS
    pkt[17] = 50;   // total length = 50 (20 IP + 30 UDP)
    pkt[22] = 64;   // identification
    pkt[23] = 17;   // protocol = UDP
    pkt[26..30].copy_from_slice(&[10, 0, 0, 1]); // src IP
    pkt[30..34].copy_from_slice(&[10, 0, 0, 2]); // dst IP

    // Compute valid IPv4 header checksum
    let mut sum = 0u32;
    for i in (14..24).step_by(2) {
        let word = ((pkt[i] as u32) << 8) | (pkt[i + 1] as u32);
        sum = sum.wrapping_add(word);
        if sum > 0xFFFF {
            sum = (sum & 0xFFFF) + 1;
        }
    }
    while sum > 0xFFFF {
        sum = (sum & 0xFFFF) + 1;
    }
    let csum = !(sum as u16);
    pkt[24] = (csum >> 8) as u8;
    pkt[25] = (csum & 0xFF) as u8;

    // UDP header (8 bytes starting at pkt[34])
    pkt[34..36].copy_from_slice(&[0x04, 0xD2]); // src port 1234
    pkt[36..38].copy_from_slice(&[0x01, 0xBB]); // dst port 443
    pkt[38..40].copy_from_slice(&[0, 30]);      // UDP length = 30
    // UDP checksum left as 0 (not used in header verification)

    // UDP payload (22 bytes starting at pkt[42])
    for i in 42..64 {
        pkt[i] = 0x41;
    }

    let iters = 2_000_000;
    let mut best_ns = u64::MAX;
    let mut best_checksum = 0u64;

    for _ in 0..5 {
        let start = Instant::now();
        let mut checksum = 0u64;
        for _ in 0..iters {
            if let Ok(packet) = etherparse::SlicedPacket::from_ethernet(black_box(&pkt)) {
                if let Some(transport) = packet.transport {
                    if let etherparse::TransportSlice::Udp(udp) = transport {
                        let dst_port = udp.destination_port();
                        let payload_len = udp.payload().len();
                        checksum += dst_port as u64 + payload_len as u64;
                    }
                }
            }
        }
        let elapsed = start.elapsed().as_nanos() as u64;

        if elapsed < best_ns {
            best_ns = elapsed;
            best_checksum = checksum;
        }
    }

    println!("BENCH|net_parse_packet|etherparse|{}|iters={}|{}", best_ns, iters, best_checksum);
}

fn bench_elf_parse() {
    let mut elf = vec![0u8; 8192];

    // ELF64 LE x86-64 header (64 bytes)
    elf[0] = 0x7F; elf[1] = b'E'; elf[2] = b'L'; elf[3] = b'F';
    elf[4] = 2;  // ELFCLASS64
    elf[5] = 1;  // ELFDATA2LSB
    elf[6] = 1;  // EV_CURRENT
    elf[7] = 0;  // ELFOSABI_SYSV

    // e_type = 2 (ET_EXEC)
    elf[16] = 2;
    elf[17] = 0;
    // e_machine = 62 (x86-64)
    elf[18] = 62;
    elf[19] = 0;
    // e_version = 1
    elf[20] = 1;
    elf[21] = 0;
    elf[22] = 0;
    elf[23] = 0;

    // e_entry = 0x401000 (little endian)
    elf[24] = 0x00;
    elf[25] = 0x10;
    elf[26] = 0x40;
    elf[27] = 0;
    elf[28] = 0;
    elf[29] = 0;
    elf[30] = 0;
    elf[31] = 0;

    // e_phoff = 64
    elf[32] = 64;
    elf[33] = 0;
    elf[34] = 0;
    elf[35] = 0;
    elf[36] = 0;
    elf[37] = 0;
    elf[38] = 0;
    elf[39] = 0;

    // e_shoff = 512
    elf[40] = 0;
    elf[41] = 2;
    elf[42] = 0;
    elf[43] = 0;
    elf[44] = 0;
    elf[45] = 0;
    elf[46] = 0;
    elf[47] = 0;

    // e_flags = 0
    elf[48] = 0;
    elf[49] = 0;
    elf[50] = 0;
    elf[51] = 0;

    // e_ehsize = 64
    elf[52] = 64;
    elf[53] = 0;
    // e_phentsize = 56
    elf[54] = 56;
    elf[55] = 0;
    // e_phnum = 8
    elf[56] = 8;
    elf[57] = 0;
    // e_shentsize = 64
    elf[58] = 64;
    elf[59] = 0;
    // e_shnum = 8
    elf[60] = 8;
    elf[61] = 0;
    // e_shstrndx = 0
    elf[62] = 0;
    elf[63] = 0;

    // 8 program headers at offset 64 (56 bytes each)
    for i in 0..8 {
        let offset = 64 + i * 56;
        // p_type = PT_LOAD (1)
        elf[offset] = 1;
        elf[offset + 1] = 0;
        elf[offset + 2] = 0;
        elf[offset + 3] = 0;

        // p_offset = 1024 + i*512
        let p_offset = 1024 + (i as u64) * 512;
        elf[offset + 4] = (p_offset & 0xFF) as u8;
        elf[offset + 5] = ((p_offset >> 8) & 0xFF) as u8;
        elf[offset + 6] = ((p_offset >> 16) & 0xFF) as u8;
        elf[offset + 7] = ((p_offset >> 24) & 0xFF) as u8;
        elf[offset + 8] = 0;
        elf[offset + 9] = 0;
        elf[offset + 10] = 0;
        elf[offset + 11] = 0;

        // p_vaddr = 0x400000 + i*4096
        let p_vaddr = 0x400000 + (i as u64) * 4096;
        elf[offset + 12] = (p_vaddr & 0xFF) as u8;
        elf[offset + 13] = ((p_vaddr >> 8) & 0xFF) as u8;
        elf[offset + 14] = ((p_vaddr >> 16) & 0xFF) as u8;
        elf[offset + 15] = ((p_vaddr >> 24) & 0xFF) as u8;
        elf[offset + 16] = 0;
        elf[offset + 17] = 0;
        elf[offset + 18] = 0;
        elf[offset + 19] = 0;

        // p_paddr = same as p_vaddr
        elf[offset + 20] = (p_vaddr & 0xFF) as u8;
        elf[offset + 21] = ((p_vaddr >> 8) & 0xFF) as u8;
        elf[offset + 22] = ((p_vaddr >> 16) & 0xFF) as u8;
        elf[offset + 23] = ((p_vaddr >> 24) & 0xFF) as u8;
        elf[offset + 24] = 0;
        elf[offset + 25] = 0;
        elf[offset + 26] = 0;
        elf[offset + 27] = 0;

        // p_filesz = 512
        elf[offset + 28] = 0;
        elf[offset + 29] = 2;
        elf[offset + 30] = 0;
        elf[offset + 31] = 0;
        elf[offset + 32] = 0;
        elf[offset + 33] = 0;
        elf[offset + 34] = 0;
        elf[offset + 35] = 0;

        // p_memsz = 512
        elf[offset + 36] = 0;
        elf[offset + 37] = 2;
        elf[offset + 38] = 0;
        elf[offset + 39] = 0;
        elf[offset + 40] = 0;
        elf[offset + 41] = 0;
        elf[offset + 42] = 0;
        elf[offset + 43] = 0;

        // p_flags = 0
        elf[offset + 44] = 0;
        elf[offset + 45] = 0;
        elf[offset + 46] = 0;
        elf[offset + 47] = 0;

        // p_align = 4096
        elf[offset + 48] = 0;
        elf[offset + 49] = 16;
        elf[offset + 50] = 0;
        elf[offset + 51] = 0;
        elf[offset + 52] = 0;
        elf[offset + 53] = 0;
        elf[offset + 54] = 0;
        elf[offset + 55] = 0;
    }

    // 8 section headers at offset 512 (64 bytes each)
    for i in 0..8 {
        let offset = 512 + i * 64;
        // sh_name = 0
        // sh_type = 1 (SHT_PROGBITS)
        elf[offset + 4] = 1;
        elf[offset + 5] = 0;
        elf[offset + 6] = 0;
        elf[offset + 7] = 0;

        // sh_offset = 1024 + i*512
        let sh_offset = 1024 + (i as u64) * 512;
        elf[offset + 24] = (sh_offset & 0xFF) as u8;
        elf[offset + 25] = ((sh_offset >> 8) & 0xFF) as u8;
        elf[offset + 26] = ((sh_offset >> 16) & 0xFF) as u8;
        elf[offset + 27] = ((sh_offset >> 24) & 0xFF) as u8;
        elf[offset + 28] = 0;
        elf[offset + 29] = 0;
        elf[offset + 30] = 0;
        elf[offset + 31] = 0;

        // sh_size = 512
        elf[offset + 32] = 0;
        elf[offset + 33] = 2;
        elf[offset + 34] = 0;
        elf[offset + 35] = 0;
        elf[offset + 36] = 0;
        elf[offset + 37] = 0;
        elf[offset + 38] = 0;
        elf[offset + 39] = 0;

        // sh_addralign = 16
        elf[offset + 48] = 16;
        elf[offset + 49] = 0;
        elf[offset + 50] = 0;
        elf[offset + 51] = 0;
        elf[offset + 52] = 0;
        elf[offset + 53] = 0;
        elf[offset + 54] = 0;
        elf[offset + 55] = 0;
    }

    let iters = 100_000;
    let mut best_ns = u64::MAX;
    let mut best_checksum = 0u64;

    for _ in 0..5 {
        let start = Instant::now();
        let mut checksum = 0u64;
        for _ in 0..iters {
            if let Ok(parsed) = goblin::elf::Elf::parse(black_box(&elf)) {
                checksum += parsed.program_headers.len() as u64
                    + parsed.section_headers.len() as u64
                    + parsed.entry;
            }
        }
        let elapsed = start.elapsed().as_nanos() as u64;

        if elapsed < best_ns {
            best_ns = elapsed;
            best_checksum = checksum;
        }
    }

    println!("BENCH|elf_parse|goblin|{}|iters={}|{}", best_ns, iters, best_checksum);
}

fn bench_buddy_alloc() {
    use buddy_system_allocator::FrameAllocator;

    let mut allocator = FrameAllocator::<32>::new();
    allocator.add_frame(0, 1024);

    let iters = 50_000;
    let mut best_ns = u64::MAX;
    let mut best_checksum = 0u64;

    for _ in 0..5 {
        let start = Instant::now();
        let mut checksum = 0u64;

        for _ in 0..iters {
            let p0 = allocator.alloc(1).unwrap(); let p1 = allocator.alloc(1).unwrap();
            let p2 = allocator.alloc(1).unwrap(); let p3 = allocator.alloc(1).unwrap();
            let p4 = allocator.alloc(1).unwrap(); let p5 = allocator.alloc(1).unwrap();
            let p6 = allocator.alloc(1).unwrap(); let p7 = allocator.alloc(1).unwrap();
            let q0 = allocator.alloc(4).unwrap(); let q1 = allocator.alloc(4).unwrap();
            let r0 = allocator.alloc(16).unwrap();
            checksum += 11;
            allocator.dealloc(p0, 1); allocator.dealloc(p1, 1);
            allocator.dealloc(p2, 1); allocator.dealloc(p3, 1);
            allocator.dealloc(p4, 1); allocator.dealloc(p5, 1);
            allocator.dealloc(p6, 1); allocator.dealloc(p7, 1);
            allocator.dealloc(q0, 4); allocator.dealloc(q1, 4);
            allocator.dealloc(r0, 16);
        }

        let elapsed = start.elapsed().as_nanos() as u64;

        if elapsed < best_ns {
            best_ns = elapsed;
            best_checksum = checksum;
        }
    }

    println!("BENCH|buddy_alloc|buddy_system_allocator|{}|iters={}|{}", best_ns, iters, best_checksum);
}

fn bench_slab_pool() {
    use slab::Slab;

    let iters = 50_000;
    let mut best_ns = u64::MAX;
    let mut best_checksum = 0u64;

    let mut slab = Slab::<u64>::with_capacity(1024);
    let mut keys = [0usize; 16];
    for _ in 0..5 {
        let start = Instant::now();
        let mut checksum = 0u64;

        for _ in 0..iters {
            for i in 0..16 {
                keys[i] = slab.insert(black_box(i as u64));
            }
            checksum += 16;
            for i in 0..16 {
                black_box(slab.remove(keys[i]));
            }
        }

        let elapsed = start.elapsed().as_nanos() as u64;

        if elapsed < best_ns {
            best_ns = elapsed;
            best_checksum = checksum;
        }
    }

    println!("BENCH|slab_pool|slab|{}|iters={}|{}", best_ns, iters, best_checksum);
}

fn bench_page_table() {
    let iters = 5_000_000;
    let mut best_ns = u64::MAX;
    let mut best_checksum = 0u64;

    for _ in 0..5 {
        let start = Instant::now();
        let mut checksum = 0u64;

        for i in 0..iters {
            let va = 0xFFFF_8880_0000_0000u64
                .wrapping_add((i as u64).wrapping_mul(0x1_2345_6789) & 0x0000_7FFF_FFFF_FFFF);
            let va = black_box(va);

            let p4 = (va >> 39) & 0x1FF;
            let p3 = (va >> 30) & 0x1FF;
            let p2 = (va >> 21) & 0x1FF;
            let p1 = (va >> 12) & 0x1FF;
            let page_offset = va & 0xFFF;

            checksum += p4 + p3 + p2 + p1 + page_offset;
        }

        let elapsed = start.elapsed().as_nanos() as u64;

        if elapsed < best_ns {
            best_ns = elapsed;
            best_checksum = checksum;
        }
    }

    println!("BENCH|page_table|x86_64|{}|iters={}|{}", best_ns, iters, best_checksum);
}

fn bench_acpi_checksum() {
    let buf = vec![0u8; 65536];
    let buf: Vec<u8> = (0..buf.len()).map(|i| ((i as u64 * 131 + 7) & 0xFF) as u8).collect();

    let iters = 10_000;
    let mut best_ns = u64::MAX;
    let mut best_checksum = 0u64;

    for _ in 0..5 {
        let start = Instant::now();
        let mut checksum = 0u64;

        for _ in 0..iters {
            let sum = black_box(&buf).iter().fold(0u8, |a, &b| a.wrapping_add(b));
            checksum += sum as u64;
        }

        let elapsed = start.elapsed().as_nanos() as u64;

        if elapsed < best_ns {
            best_ns = elapsed;
            best_checksum = checksum;
        }
    }

    println!("BENCH|acpi_checksum|rust-std|{}|iters={}|{}", best_ns, iters, best_checksum);
}