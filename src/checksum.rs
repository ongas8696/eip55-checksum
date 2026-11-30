use crate::keccak::keccak256;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddressError {
    Empty,
    BadPrefix,
    BadLength(usize),
    BadHex(char),
}

impl fmt::Display for AddressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "address is empty"),
            Self::BadPrefix => write!(f, "prefix has no address"),
            Self::BadLength(len) => write!(f, "expected 40 hex chars, got {len}"),
            Self::BadHex(ch) => write!(f, "invalid hex character: {ch}"),
        }
    }
}

impl std::error::Error for AddressError {}

pub fn normalize(input: &str) -> Result<String, AddressError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(AddressError::Empty);
    }

    let body = if let Some(rest) = trimmed.strip_prefix("0x").or_else(|| trimmed.strip_prefix("0X")) {
        if rest.is_empty() {
            return Err(AddressError::BadPrefix);
        }
        rest
    } else {
        trimmed
    };

    if body.len() != 40 {
        return Err(AddressError::BadLength(body.len()));
    }

    for ch in body.chars() {
        if !ch.is_ascii_hexdigit() {
            return Err(AddressError::BadHex(ch));
        }
    }

    Ok(body.to_ascii_lowercase())
}

pub fn checksum(input: &str) -> Result<String, AddressError> {
    let lower = normalize(input)?;
    let hash = keccak256(lower.as_bytes());
    let mut out = String::with_capacity(42);
    out.push_str("0x");

    for (i, ch) in lower.chars().enumerate() {
        let nibble = if i % 2 == 0 {
            hash[i / 2] >> 4
        } else {
            hash[i / 2] & 0x0f
        };

        if ch.is_ascii_alphabetic() && nibble >= 8 {
            out.push(ch.to_ascii_uppercase());
        } else {
            out.push(ch);
        }
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::{checksum, normalize, AddressError};

    #[test]
    fn normalizes_prefix_and_case() {
        assert_eq!(
            normalize(" 0XFB6916095CA1DF60BB79CE92CE3EA74C37C5D359 ").unwrap(),
            "fb6916095ca1df60bb79ce92ce3ea74c37c5d359"
        );
    }

    #[test]
    fn rejects_bad_length() {
        assert_eq!(normalize("0x1234"), Err(AddressError::BadLength(4)));
    }

    #[test]
    fn rejects_bad_hex() {
        assert_eq!(
            normalize("0xfb6916095ca1df60bb79ce92ce3ea74c37c5d35z"),
            Err(AddressError::BadHex('z'))
        );
    }

    #[test]
    fn checksums_known_vectors() {
        let vectors = [
            (
                "0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359",
                "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359",
            ),
            (
                "0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed",
                "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed",
            ),
            (
                "0xdbf03b407c01e7cd3cbea99509d93f8dddc8c6fb",
                "0xdbF03B407c01E7cD3CBea99509d93f8DDDC8C6FB",
            ),
            (
                "0xd1220a0cf47c7b9be7a2e6ba89f429762e7b9adb",
                "0xD1220A0cf47c7B9Be7A2E6BA89F429762e7b9aDb",
            ),
        ];

        for (input, expected) in vectors {
            assert_eq!(checksum(input).unwrap(), expected);
        }
    }

    #[test]
    fn empty_input_is_error() {
        assert_eq!(checksum("   "), Err(AddressError::Empty));
    }
}
