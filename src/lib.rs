use bytes::{BufMut, BytesMut};

/// The size of a machine word in bytes.
const WORD_SIZE: usize = std::mem::size_of::<usize>();

/// Valid header name characters
///
/// ```not_rust
///       field-name     = token
///       separators     = "(" | ")" | "<" | ">" | "@"
///                      | "," | ";" | ":" | "\" | <">
///                      | "/" | "[" | "]" | "?" | "="
///                      | "{" | "}" | SP | HT
///       token          = 1*tchar
///       tchar          = "!" / "#" / "$" / "%" / "&" / "'" / "*"
///                      / "+" / "-" / "." / "^" / "_" / "`" / "|" / "~"
///                      / DIGIT / ALPHA
///                      ; any VCHAR, except delimiters
/// ```
// HEADER_CHARS maps every byte that is 128 or larger to 0 so everything that is
// mapped by HEADER_CHARS, maps to a valid single-byte UTF-8 codepoint.
#[rustfmt::skip]
const HEADER_CHARS: [u8; 256] = [
    //  0      1      2      3      4      5      6      7      8      9
        0,     0,     0,     0,     0,     0,     0,     0,     0,     0, //   x
        0,     0,     0,     0,     0,     0,     0,     0,     0,     0, //  1x
        0,     0,     0,     0,     0,     0,     0,     0,     0,     0, //  2x
        0,     0,     0,  b'!',     0,  b'#',  b'$',  b'%',  b'&', b'\'', //  3x
        0,     0,  b'*',  b'+',     0,  b'-',  b'.',     0,  b'0',  b'1', //  4x
     b'2',  b'3',  b'4',  b'5',  b'6',  b'7',  b'8',  b'9',     0,     0, //  5x
        0,     0,     0,     0,     0,  b'a',  b'b',  b'c',  b'd',  b'e', //  6x
     b'f',  b'g',  b'h',  b'i',  b'j',  b'k',  b'l',  b'm',  b'n',  b'o', //  7x
     b'p',  b'q',  b'r',  b's',  b't',  b'u',  b'v',  b'w',  b'x',  b'y', //  8x
     b'z',     0,     0,     0,  b'^',  b'_',  b'`',  b'a',  b'b',  b'c', //  9x
     b'd',  b'e',  b'f',  b'g',  b'h',  b'i',  b'j',  b'k',  b'l',  b'm', // 10x
     b'n',  b'o',  b'p',  b'q',  b'r',  b's',  b't',  b'u',  b'v',  b'w', // 11x
     b'x',  b'y',  b'z',     0,  b'|',     0,  b'~',     0,     0,     0, // 12x
        0,     0,     0,     0,     0,     0,     0,     0,     0,     0, // 13x
        0,     0,     0,     0,     0,     0,     0,     0,     0,     0, // 14x
        0,     0,     0,     0,     0,     0,     0,     0,     0,     0, // 15x
        0,     0,     0,     0,     0,     0,     0,     0,     0,     0, // 16x
        0,     0,     0,     0,     0,     0,     0,     0,     0,     0, // 17x
        0,     0,     0,     0,     0,     0,     0,     0,     0,     0, // 18x
        0,     0,     0,     0,     0,     0,     0,     0,     0,     0, // 19x
        0,     0,     0,     0,     0,     0,     0,     0,     0,     0, // 20x
        0,     0,     0,     0,     0,     0,     0,     0,     0,     0, // 21x
        0,     0,     0,     0,     0,     0,     0,     0,     0,     0, // 22x
        0,     0,     0,     0,     0,     0,     0,     0,     0,     0, // 23x
        0,     0,     0,     0,     0,     0,     0,     0,     0,     0, // 24x
        0,     0,     0,     0,     0,     0                              // 25x
];

pub(crate) struct WordRegister {
    val: usize,
}

/// A helper structure for performing word-sized operations on bytes.
///
/// `WordRegister` wraps a `usize` to allow efficient checking and manipulation of bytes
/// within a machine word. This is typically used for optimizing string scanning or
/// parsing operations where checking 4 or 8 bytes at a time is faster than checking
/// them individually.
impl WordRegister {
    /// Creates a new, zero‑initialised buffer.
    #[inline]
    pub const fn new() -> Self {
        Self { val: 0 }
    }

    /// Returns `true` if any byte in the buffer is zero (null byte).
    ///
    /// This method uses bitwise hacks (often referred to as the "Mycroft" or "Alan Mycroft"
    /// algorithm) to determine if a zero byte exists within the word without branching
    /// on individual bytes.
    #[inline]
    pub fn contains_zero(&self) -> bool {
        let val = self.val;
        const ONES: usize = usize::MAX / 0xFF;
        const HIGHS: usize = ONES << 7;
        ((val.wrapping_sub(ONES)) & !val & HIGHS) != 0
    }

    /// Writes a single byte at the given byte index.
    ///
    /// The index `idx` corresponds to the byte position within the `usize`, where `0`
    /// is the most significant byte.
    ///
    /// # Arguments
    ///
    /// * `idx` - The byte index to write to (0-indexed).
    /// * `byte` - The `u8` value to write.
    #[inline]
    pub fn set(&mut self, idx: usize, byte: u8) {
        let shift = (core::mem::size_of::<usize>() - 1 - idx) * 8;
        let mask = !(0xFFusize << shift);
        self.val = (self.val & mask) | ((byte as usize) << shift);
    }

    /// Returns the raw `usize` value contained in the register.
    #[inline]
    pub const fn value(&self) -> usize {
        self.val
    }
}

pub fn header_to_lower(bytes: &[u8]) -> Option<BytesMut> {
    let mut dst = BytesMut::with_capacity(bytes.len());
    for &b in bytes {
        let b = HEADER_CHARS[b as usize];
        if b == 0 {
            return None;
        }
        dst.put_u8(b);
    }
    Some(dst)
}

pub fn header_to_lower_optimized(bytes: &[u8]) -> Option<BytesMut> {
    let mut dst = BytesMut::with_capacity(bytes.len());
    let mut buf = bytes;

    if WORD_SIZE >= 4 {
        while buf.len() >= WORD_SIZE {
            let chunk = &buf[..WORD_SIZE];
            let mut register = WordRegister::new();

            for (i, &b) in chunk.iter().enumerate() {
                let mapped = HEADER_CHARS[b as usize];
                register.set(i, mapped);
            }

            if register.contains_zero() {
                return None;
            }

            #[cfg(target_pointer_width = "64")]
            {
                dst.put_u64(register.value() as u64);
            }
            #[cfg(target_pointer_width = "32")]
            {
                dst.put_u32(register.value() as u32);
            }

            buf = &buf[WORD_SIZE..];
        }
    }

    // Process remaining bytes
    for &b in buf.iter() {
        let mapped = HEADER_CHARS[b as usize];
        if mapped == 0 {
            return None;
        }
        dst.put_u8(mapped);
    }

    Some(dst)
}
#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};

    /// Helper that compares the results of the two functions.
    fn compare(input: &[u8]) {
        let a = header_to_lower(input);
        let b = header_to_lower_optimized(input);
        assert_eq!(
            a.is_some(),
            b.is_some(),
            "mismatch on presence for input: {:?}",
            input
        );
        if let (Some(a_buf), Some(b_buf)) = (a, b) {
            // BytesMut implements PartialEq via its contents
            assert_eq!(a_buf, b_buf, "different output for input: {:?}", input);
        }
    }

    #[test]
    fn empty_input() {
        compare(b"");
    }

    #[test]
    fn simple_valid_headers() {
        compare(b"content-type");
        compare(b"HOST");
        compare(b"X-Custom-Header123");
        compare(b"accept-encoding");
    }

    #[test]
    fn invalid_characters() {
        // space is not allowed
        assert!(header_to_lower(b"bad header").is_none());
        assert!(header_to_lower_optimized(b"bad header").is_none());

        // control character
        assert!(header_to_lower(b"foo\x01bar").is_none());
        assert!(header_to_lower_optimized(b"foo\x01bar").is_none());

        // delimiter not in the allowed set
        assert!(header_to_lower(b"foo,bar").is_none());
        assert!(header_to_lower_optimized(b"foo,bar").is_none());
    }

    #[test]
    fn all_valid_characters() {
        // Iterate over the whole 0..=255 range and collect the bytes that map to a non‑zero value.
        let mut valid = Vec::new();
        for i in 0u8..=255 {
            if HEADER_CHARS[i as usize] != 0 {
                valid.push(i);
            }
        }
        // Test a few random slices of the valid set.
        compare(&valid);
        compare(&valid[0..1]); // single byte
        compare(&valid[0..WORD_SIZE]); // exactly one word
        compare(&valid[0..WORD_SIZE + 3]); // word + remainder
    }

    #[test]
    fn word_boundary_lengths() {
        // Length exactly WORD_SIZE
        let mut buf = vec![b'A'; WORD_SIZE];
        compare(&buf);

        // Length WORD_SIZE + 1
        buf.push(b'B');
        compare(&buf);

        // Length WORD_SIZE * 3 + 2
        let buf = vec![b'Z'; WORD_SIZE * 3 + 2];
        compare(&buf);
    }

    #[test]
    fn exhaustive_small_inputs() {
        // Exhaustively test all possible 2‑byte inputs (256² = 65536 cases)
        for b0 in 0u8..=255 {
            for b1 in 0u8..=255 {
                let input = [
                    b0, b1, b0, b1, b0, b1, b0, b1, b0, b1, b0, b1, b0, b1, b0, b1, b0, b1,
                ];
                compare(&input);
            }
        }
    }

    #[test]
    fn random_long_inputs() {
        let mut rng = StdRng::seed_from_u64(0xdeadbeef);
        for _ in 0..1000 {
            let len = rng.random_range(0..128);
            let mut data = Vec::with_capacity(len);
            for _ in 0..len {
                // 80 % chance to pick a valid character, 20 % invalid.
                let byte = if rng.random_bool(0.8) {
                    // pick a random index where HEADER_CHARS != 0
                    let idx = rng.random_range(0..256);
                    let mut i = idx;
                    while HEADER_CHARS[i] == 0 {
                        i = (i + 1) % 256;
                    }
                    i as u8
                } else {
                    // pick an invalid byte (guaranteed to map to 0)
                    let mut i = rng.random_range(0..256);
                    while HEADER_CHARS[i] != 0 {
                        i = (i + 1) % 256;
                    }
                    i as u8
                };
                data.push(byte);
            }
            compare(&data);
        }
    }
}
