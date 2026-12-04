use std::num::Wrapping;
// based on https://en.wikipedia.org/wiki/MD5#Pseudocode and https://www.rfc-editor.org/info/rfc1321/

const MD5_TABLE_S: [u32; 64] = [
    // EOL comments to prevent rustfmt from messing up the formatting
    7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, //
    5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, //
    4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, //
    6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
];

const MD5_TABLE_K: [u32; 64] = [
    // EOL comments to prevent rustfmt from messing up the formatting
    0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, //
    0xf57c0faf, 0x4787c62a, 0xa8304613, 0xfd469501, //
    0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, //
    0x6b901122, 0xfd987193, 0xa679438e, 0x49b40821, //
    0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, //
    0xd62f105d, 0x02441453, 0xd8a1e681, 0xe7d3fbc8, //
    0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed, //
    0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a, //
    0xfffa3942, 0x8771f681, 0x6d9d6122, 0xfde5380c, //
    0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70, //
    0x289b7ec6, 0xeaa127fa, 0xd4ef3085, 0x04881d05, //
    0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665, //
    0xf4292244, 0x432aff97, 0xab9423a7, 0xfc93a039, //
    0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1, //
    0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, //
    0xf7537e82, 0xbd3af235, 0x2ad7d2bb, 0xeb86d391,
];

const PADDING: [u8; 64] = {
    let mut pad = [0; 64];
    pad[0] = 0x80;
    pad
};

#[cfg(test)]
fn k_generator(index: usize) -> u32 {
    (((index + 1) as f64).sin().abs() * ((1u64 << 32) as f64)).floor() as u32
}

#[test]
fn test_k() {
    for (i, k) in MD5_TABLE_K.iter().copied().enumerate() {
        assert_eq!(k, k_generator(i));
    }
}

const ABCD0: [u32; 4] = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476];

const CHUNK_LEN: u8 = 64;
const CHUNK_LEN_MASK: u8 = CHUNK_LEN - 1;

#[derive(Debug, Clone)]
pub struct Md5Hasher {
    msg_len: Wrapping<u64>,
    abcd: [u32; 4],
    partial_chunk_data: [u8; CHUNK_LEN as usize],
    partial_chunk_len: u8,
}

impl Md5Hasher {
    pub fn new() -> Self {
        Self {
            msg_len: Wrapping(0),
            abcd: ABCD0,
            partial_chunk_data: [0; CHUNK_LEN as usize],
            partial_chunk_len: 0,
        }
    }

    pub fn new_with_prefix(prefix: &[u8]) -> Self {
        let mut state = Self::new();
        state.msg_len.0 = prefix.len().wrapping_mul(8) as u64;
        state.push_bytes_when_empty_partial_chunk(prefix);
        state
    }

    pub fn push_byte(&mut self, b: u8) {
        self.msg_len += 8;
        self.append_partial_chunk_data(&[b]);
    }

    pub fn push_bytes(&mut self, bytes: &[u8]) {
        self.msg_len += bytes.len().wrapping_mul(8) as u64;

        let prefix = bytes
            .len()
            .min((CHUNK_LEN - self.partial_chunk_len) as usize);

        let (head, tail) = bytes.split_at(prefix);

        self.append_partial_chunk_data(head);

        if !tail.is_empty() {
            self.push_bytes_when_empty_partial_chunk(tail);
        }
    }

    #[inline]
    fn append_partial_chunk_data(&mut self, data: &[u8]) {
        self.partial_chunk_data[self.partial_chunk_len as usize..][..data.len()]
            .copy_from_slice(data);
        self.partial_chunk_len += data.len() as u8;
        debug_assert!(self.partial_chunk_len <= CHUNK_LEN);
        self.partial_chunk_len &= CHUNK_LEN_MASK;
        if self.partial_chunk_len == 0 {
            finish_chunk(&mut self.abcd, &self.partial_chunk_data);
        }
    }

    #[inline]
    fn push_bytes_when_empty_partial_chunk(&mut self, prefix: &[u8]) {
        debug_assert_eq!(self.partial_chunk_len, 0);
        let (chunks, tail) = prefix.as_chunks();
        for chunk in chunks {
            finish_chunk(&mut self.abcd, chunk);
        }
        self.partial_chunk_data[..tail.len()].copy_from_slice(tail);
        self.partial_chunk_len = tail.len() as u8;
    }

    pub fn finish(mut self) -> [u8; 16] {
        let msg_len = self.msg_len.0;

        let padding = padding(self.partial_chunk_len);
        self.push_bytes(&PADDING[..padding as usize]);
        debug_assert_eq!(self.partial_chunk_len, 56);
        self.push_bytes(&msg_len.to_le_bytes());
        debug_assert_eq!(self.partial_chunk_len, 0);

        for i in &mut self.abcd {
            *i = i.to_le();
        }

        unsafe { std::mem::transmute(self.abcd) }
    }
}

impl Default for Md5Hasher {
    fn default() -> Self {
        Self::new()
    }
}

fn padding(partial_chunk_len: u8) -> u8 {
    ((64 + 55 - partial_chunk_len) & CHUNK_LEN_MASK) + 1
}

#[test]
fn unified_padding() {
    for partial_chunk_len in 0..64 {
        let un_unified_padding = match partial_chunk_len {
            0..56 => 56 - partial_chunk_len,
            56..64 => 56 + 64 - partial_chunk_len,
            _ => unreachable!(),
        };

        let unified_padding = padding(partial_chunk_len);
        assert_eq!(unified_padding, un_unified_padding);
    }
}

fn finish_chunk(abcd: &mut [u32; 4], chunk: &[u8; 64]) {
    let [mut a, mut b, mut c, mut d] = *abcd;

    let m: [u32; 16] = std::array::from_fn(|idx| {
        u32::from_le_bytes(*chunk[idx * 4..idx * 4 + 4].as_array().unwrap())
    });

    for i in 0..(CHUNK_LEN as u32) {
        let (f, g);
        match i {
            0..=15 => {
                f = (b & c) | (!b & d);
                g = i;
            }
            16..=31 => {
                f = (d & b) | (!d & c);
                g = (5 * i + 1) & 0xF
            }
            32..=47 => {
                f = b ^ c ^ d;
                g = (3 * i + 5) & 0xF;
            }
            48..=63 => {
                f = c ^ (b | !d);
                g = (7 * i) & 0xF;
            }
            _ => unreachable!(),
        };

        let mut f = Wrapping(f);
        f += a;
        f += MD5_TABLE_K[i as usize];
        f += m[g as usize];

        a = d;
        d = c;
        c = b;
        b = b.wrapping_add(f.0.rotate_left(MD5_TABLE_S[i as usize]));
    }

    abcd[0] = abcd[0].wrapping_add(a);
    abcd[1] = abcd[1].wrapping_add(b);
    abcd[2] = abcd[2].wrapping_add(c);
    abcd[3] = abcd[3].wrapping_add(d);
}

pub fn format_digest(digest: [u8; 16]) -> String {
    format!("{:0>32x}", u128::from_be_bytes(digest))
}

// example based on https://en.wikipedia.org/wiki/MD5#MD5_hashes

#[cfg(test)]
fn test_md5(data: &[u8], hash: &str) {
    let digest = Md5Hasher::new_with_prefix(data).finish();
    assert_eq!(format_digest(digest), hash);
}

#[test]
fn md5_empty_string() {
    test_md5(b"", "d41d8cd98f00b204e9800998ecf8427e");
}

#[test]
fn md5_lazy_dog() {
    test_md5(
        b"The quick brown fox jumps over the lazy dog",
        "9e107d9d372bb6826bd81d3542a419d6",
    );
}

#[test]
fn md5_lazy_dog_dot() {
    test_md5(
        b"The quick brown fox jumps over the lazy dog.",
        "e4d909c290d0fb1ca068ffaddf22cbd0",
    );
}


#[cfg(test)]
fn compare_md5(prefix: &[u8], chunks: &[&[u8]]) {
    use md5::Digest;

    let mut our = Md5Hasher::new_with_prefix(prefix);
    let mut their = ::md5::Md5::new_with_prefix(prefix);

    for chunk in chunks {
        our.push_bytes(chunk);
        their.update(chunk);
    }

    assert_eq!(our.finish(), their.finalize().0);
}

#[test]
fn compare1() {
    // TODO use proptest to generate random test cases
    const EXAMPLES: &[(&[u8], &[&[u8]])] = &[
        (b"test", &[b"1", b"2", b"3"])
    ];

    for &(prefix, chunks) in EXAMPLES {
        compare_md5(prefix, chunks);
    }
}
