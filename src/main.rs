use std::env::args;
use std::io::BufReader;
use std::process::exit;
use std::{
    fs::File,
    io::{self, prelude::*},
};

fn main() {
    if args().len() < 2 {
        println!("Usage: md5-perf [FILE]");
        std::process::exit(4);
    }
    let cmd: Vec<_> = args().collect();

    let filename = cmd.get(1).unwrap();
    let f_handle = File::open(filename).unwrap();

    let mut buffered_reader = BufReader::new(f_handle);
    let mut file_d = Vec::new();
    match buffered_reader.read_to_end(&mut file_d) {
        Ok(n) => {}
        Err(err) => {
            println!("Error opening input file: {err}");
            exit(3);
        }
    }
    // Add padding to the full data before doing anything
    add_padding(&mut file_d);
    let chunks = split_to_512bits(&mut file_d);
    let K = constants();
    let s = shift_amounts_per_round();

    let mut a0: u32 = 0x67452301;
    let mut b0: u32 = 0xefcdab89;
    let mut c0: u32 = 0x98badcfe;
    let mut d0: u32 = 0x10325476;

    for chunk in chunks {
        let mut A = a0;
        let mut B = b0;
        let mut C = c0;
        let mut D = d0;
        for i in 0..64 {
            let mut F = 0;
            let mut g = 0;
            if i <= 15 {
                F = (B & C) | ((!B) & D);
                g = i;
            } else if i >= 16 && i <= 31 {
                F = (D & B) | ((!D) & C);
                g = (5 * i + 1) % 16;
            } else if i >= 32 && i <= 47 {
                F = B ^ C ^ D;
                g = (3 * i + 5) % 16;
            } else if i >= 48 && i <= 63 {
                F = C ^ (B | (!D));
                g = (7 * i) % 16;
            }
            let index = (g * 4) as usize;
            let word = u32::from_le_bytes(chunk[index..index + 4].try_into().unwrap());

            F = F.wrapping_add(A).wrapping_add(K[i]).wrapping_add(word);
            A = D;
            D = C;
            C = B;
            B = B.wrapping_add(u32::rotate_left(F, s[i]));
        }
        a0 = a0.wrapping_add(A);
        b0 = b0.wrapping_add(B);
        c0 = c0.wrapping_add(C);
        d0 = d0.wrapping_add(D);
    }
    let digest: Vec<u8> = [
        a0.to_le_bytes(),
        b0.to_le_bytes(),
        c0.to_le_bytes(),
        d0.to_le_bytes(),
    ]
    .concat();
    for byte in digest {
        print!("{:02x}", byte);
    }
}

fn add_padding(file_d: &mut Vec<u8>) {
    let original_length_in_bits = file_d.len() * 8;

    file_d.push(0x80);

    while (file_d.len() % 64) != 56 {
        file_d.push(0);
    }
    file_d.extend_from_slice(&original_length_in_bits.to_le_bytes());
}
//
// split input data to 512 bits chunks and return iter over previously padded data
fn split_to_512bits(file_d_padded: &mut Vec<u8>) -> impl Iterator<Item = &[u8]> {
    file_d_padded.chunks(64)
}

// s specifies the per-round shift amounts
fn shift_amounts_per_round() -> [u32; 64] {
    let s: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5,
        9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10,
        15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];
    s
}

fn constants() -> [u32; 64] {
    let mut K = [0; 64];
    for i in 0..64 {
        let sin_abs = (i as f64 + 1 as f64).sin().abs();
        let pow = (2 as u64).pow(32);
        let floor = (pow as f64 * sin_abs).floor();
        K[i as usize] = floor as u32;
    }
    return K;
}
