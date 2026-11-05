//! Version-two nested-call vectors: u32 little-endian count, followed by
//! u32 little-endian byte length and UTF-8 bytes for each string.

const MAX_PARAMETER_BYTES: usize = 65_536;
const MAX_RESULT_BYTES: usize = 16 * 1024 * 1024;

pub(crate) fn encode_params(values: &[String]) -> Vec<u8> {
    let mut size = 4usize;
    for value in values {
        size = size
            .checked_add(4)
            .and_then(|size| size.checked_add(value.len()))
            .expect("kal-sc: nested-call parameter length overflow");
        assert!(
            size <= MAX_PARAMETER_BYTES,
            "kal-sc: nested-call parameters exceed 65536 bytes"
        );
    }
    // The complete encoding bound also bounds count and each string length.
    let mut encoded = Vec::with_capacity(size);
    encoded.extend_from_slice(&(values.len() as u32).to_le_bytes());
    for value in values {
        encoded.extend_from_slice(&(value.len() as u32).to_le_bytes());
        encoded.extend_from_slice(value.as_bytes());
    }
    encoded
}

fn read_u32(bytes: &[u8], offset: &mut usize) -> usize {
    let end = offset
        .checked_add(4)
        .expect("kal-sc: result offset overflow");
    let value = bytes
        .get(*offset..end)
        .expect("kal-sc: truncated nested-call vector");
    *offset = end;
    u32::from_le_bytes(value.try_into().unwrap()) as usize
}

pub(crate) fn decode_results(bytes: &[u8]) -> Vec<String> {
    assert!(
        bytes.len() <= MAX_RESULT_BYTES,
        "kal-sc: nested-call results exceed 16 MiB"
    );
    let mut offset = 0;
    let count = read_u32(bytes, &mut offset);
    // Check before reserving: even an empty string needs a four-byte length.
    assert!(
        count <= (bytes.len() - offset) / 4,
        "kal-sc: invalid nested-call result count"
    );
    let mut values = Vec::with_capacity(count);
    for _ in 0..count {
        let length = read_u32(bytes, &mut offset);
        let end = offset
            .checked_add(length)
            .expect("kal-sc: nested-call result length overflow");
        let value = bytes
            .get(offset..end)
            .expect("kal-sc: truncated nested-call string");
        values.push(
            std::str::from_utf8(value)
                .expect("kal-sc: invalid nested-call UTF-8")
                .to_owned(),
        );
        offset = end;
    }
    assert_eq!(offset, bytes.len(), "kal-sc: trailing nested-call bytes");
    values
}

#[cfg(test)]
mod tests {
    use super::{decode_results, encode_params, MAX_PARAMETER_BYTES};
    use std::panic::catch_unwind;

    #[test]
    fn matches_little_endian_wire_vector() {
        let values = vec!["A".to_owned(), "".to_owned(), "##".to_owned()];
        let expected = [
            3, 0, 0, 0, 1, 0, 0, 0, b'A', 0, 0, 0, 0, 2, 0, 0, 0, b'#', b'#',
        ];
        assert_eq!(encode_params(&values), expected);
        assert_eq!(decode_results(&expected), values);
    }

    #[test]
    fn keeps_markers_empty_strings_unicode_and_nul_literal() {
        let values: Vec<String> = [
            "",
            "##",
            "[res]",
            "[end][end]",
            "one##two[res]three[end]",
            "\0",
            "\u{03bb}\u{1f642}",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect();
        assert_eq!(decode_results(&encode_params(&values)), values);
    }

    #[test]
    fn distinguishes_no_values_from_one_empty_value() {
        assert_eq!(encode_params(&[]), [0, 0, 0, 0]);
        assert!(decode_results(&[0, 0, 0, 0]).is_empty());
        assert_eq!(decode_results(&encode_params(&[String::new()])), [""]);
    }

    #[test]
    fn rejects_every_truncation_of_valid_frame() {
        let frame = encode_params(&["abc".to_owned(), "def".to_owned()]);
        for length in 0..frame.len() {
            assert!(catch_unwind(|| decode_results(&frame[..length])).is_err());
        }
    }

    #[test]
    fn rejects_forged_count_before_reserving() {
        for frame in [
            [u8::MAX; 4].to_vec(),
            vec![1, 0, 0, 0],
            vec![2, 0, 0, 0, 0, 0, 0, 0],
        ] {
            assert!(catch_unwind(|| decode_results(&frame)).is_err());
        }
    }

    #[test]
    fn rejects_trailing_bytes_and_oversized_item_length() {
        let mut trailing = encode_params(&[]);
        trailing.push(0);
        assert!(catch_unwind(|| decode_results(&trailing)).is_err());
        let invalid = [1, 0, 0, 0, 255, 255, 255, 255];
        assert!(catch_unwind(|| decode_results(&invalid)).is_err());
    }

    #[test]
    fn rejects_invalid_utf8() {
        let invalid = [1, 0, 0, 0, 1, 0, 0, 0, 255];
        assert!(catch_unwind(|| decode_results(&invalid)).is_err());
    }

    #[test]
    fn enforces_complete_parameter_byte_limit() {
        let exact = vec!["a".repeat(MAX_PARAMETER_BYTES - 8)];
        assert_eq!(encode_params(&exact).len(), MAX_PARAMETER_BYTES);
        assert_eq!(decode_results(&encode_params(&exact)), exact);
        assert!(catch_unwind(|| encode_params(&["a".repeat(MAX_PARAMETER_BYTES - 7)])).is_err());
        let max_empty = vec![String::new(); (MAX_PARAMETER_BYTES - 4) / 4];
        assert_eq!(encode_params(&max_empty).len(), MAX_PARAMETER_BYTES);
        assert!(catch_unwind(|| encode_params(&vec![String::new(); max_empty.len() + 1])).is_err());
    }
}
