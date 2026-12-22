//! Percent-encoding of values that are inserted into URL paths.

/// Encodes a single path segment, so IDs containing characters like `#`, `/` or spaces can't
/// change the meaning of the URL. `@` and `:` are allowed in path segments and kept as is.
#[allow(dead_code)] // usage depends on the enabled API features
pub(crate) fn encode_segment(value: &str) -> String {
    encode(value, b"@:")
}

/// Encodes a path that may span multiple segments, such as `notes/abc` for a `{+name}`
/// parameter in a discovery document. `/` is kept as is.
#[allow(dead_code)] // usage depends on the enabled API features
pub(crate) fn encode_path(value: &str) -> String {
    encode(value, b"@:/")
}

fn encode(value: &str, keep: &[u8]) -> String {
    let mut out = String::with_capacity(value.len());
    for &b in value.as_bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) || keep.contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_reserved_characters() {
        assert_eq!(
            encode_segment("en.dutch#holiday@group.v.calendar.google.com"),
            "en.dutch%23holiday@group.v.calendar.google.com"
        );
        assert_eq!(encode_segment("a/b c?d"), "a%2Fb%20c%3Fd");
        assert_eq!(encode_segment("ü"), "%C3%BC");
        assert_eq!(encode_path("notes/a b"), "notes/a%20b");
    }
}
