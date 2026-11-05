use crate::base64;
use crate::ffi;
use postcard;
use serde::{de::DeserializeOwned, Serialize};

/// Identifies which contract's state to operate on.
#[derive(Debug, Clone)]
pub enum Target {
    /// This contract's own state.
    This,
    /// A delegated contract's state. `instance` defaults to `"1"` if `None`.
    Delegate {
        contract: String,
        instance: Option<String>,
    },
}

fn encode<T: Serialize>(value: &T) -> String {
    let bytes = postcard::to_allocvec(value).unwrap();
    base64::encode(&bytes)
}

fn decode<T: DeserializeOwned>(b64: String) -> Result<T, ()> {
    let bytes = base64::decode(&b64)?;
    postcard::from_bytes(&bytes).map_err(|_| ())
}

fn delegate_key(contract: &str, instance: &Option<String>) -> String {
    format!("{}_{}", contract, instance.as_deref().unwrap_or("1"))
}

fn ffi_store(key: &str, value: &str) -> bool {
    let key_pointer = key.as_bytes().as_ptr();
    let key_length = key.len() as i32;
    let value_pointer = value.as_bytes().as_ptr();
    let value_length = value.len() as i32;
    unsafe { ffi::store_state(key_pointer, key_length, value_pointer, value_length) != 0 }
}

fn ffi_retrieve(key: &str) -> String {
    let key_pointer = key.as_bytes().as_ptr();
    let key_length = key.len() as i32;
    let buffer =
        crate::output::read_output(|| unsafe { ffi::retrieve_state(key_pointer, key_length) });
    String::from_utf8(buffer).unwrap()
}

fn ffi_clear(key: &str) {
    let key_pointer = key.as_bytes().as_ptr();
    let key_length = key.len() as i32;
    unsafe { ffi::clear_state(key_pointer, key_length) };
}

fn ffi_store_delegate(key: &str, value: &str, full_contract: &str) -> bool {
    let key_pointer = key.as_bytes().as_ptr();
    let key_length = key.len() as i32;
    let value_pointer = value.as_bytes().as_ptr();
    let value_length = value.len() as i32;
    let contract_pointer = full_contract.as_bytes().as_ptr();
    let contract_length = full_contract.len() as i32;
    unsafe {
        ffi::delegate_store_state(
            key_pointer,
            key_length,
            value_pointer,
            value_length,
            contract_pointer,
            contract_length,
        ) != 0
    }
}

fn ffi_retrieve_delegate(key: &str, full_contract: &str) -> String {
    let key_pointer = key.as_bytes().as_ptr();
    let key_length = key.len() as i32;
    let contract_pointer = full_contract.as_bytes().as_ptr();
    let contract_length = full_contract.len() as i32;
    let buffer = crate::output::read_output(|| unsafe {
        ffi::delegate_retrieve_state(key_pointer, key_length, contract_pointer, contract_length)
    });
    String::from_utf8(buffer).unwrap()
}

fn ffi_clear_delegate(key: &str, full_contract: &str) {
    let key_pointer = key.as_bytes().as_ptr();
    let key_length = key.len() as i32;
    let contract_pointer = full_contract.as_bytes().as_ptr();
    let contract_length = full_contract.len() as i32;
    unsafe {
        ffi::delegate_clear_state(key_pointer, key_length, contract_pointer, contract_length)
    };
}

// Public functions:
/// Serialize `value` with postcard+base64 and store it under `key`.
pub fn save<T: Serialize>(key: &str, value: &T, target: &Target) -> bool {
    let encoded = encode(value);
    match target {
        Target::This => ffi_store(key, &encoded),
        Target::Delegate { contract, instance } => {
            ffi_store_delegate(key, &encoded, &delegate_key(contract, instance))
        }
    }
}

/// Load and deserialize the value stored under `key`.
/// Returns `Err(())` if the key does not exist or cannot be deserialized.
pub fn load<T: DeserializeOwned>(key: &str, target: &Target) -> Result<T, ()> {
    let raw = match target {
        Target::This => ffi_retrieve(key),
        Target::Delegate { contract, instance } => {
            ffi_retrieve_delegate(key, &delegate_key(contract, instance))
        }
    };
    decode(raw)
}

/// Store a raw string value under `key`.
pub fn save_string(key: &str, value: &str, target: &Target) -> bool {
    match target {
        Target::This => ffi_store(key, value),
        Target::Delegate { contract, instance } => {
            ffi_store_delegate(key, value, &delegate_key(contract, instance))
        }
    }
}

/// Load the raw string value stored under `key`.
/// Returns `None` if the key does not exist.
pub fn load_string(key: &str, target: &Target) -> Option<String> {
    let result = match target {
        Target::This => ffi_retrieve(key),
        Target::Delegate { contract, instance } => {
            ffi_retrieve_delegate(key, &delegate_key(contract, instance))
        }
    };
    if result.is_empty() {
        None
    } else {
        Some(result)
    }
}

/// Check whether a value is stored under `key`.
pub fn exists(key: &str, target: &Target) -> bool {
    let key_pointer = key.as_bytes().as_ptr();
    let key_length = key.len() as i32;
    match target {
        Target::This => unsafe { ffi::state_exists(key_pointer, key_length) != 0 },
        Target::Delegate { contract, instance } => {
            let full_contract = delegate_key(contract, instance);
            let contract_pointer = full_contract.as_bytes().as_ptr();
            let contract_length = full_contract.len() as i32;
            unsafe {
                ffi::delegate_state_exists(
                    key_pointer,
                    key_length,
                    contract_pointer,
                    contract_length,
                ) != 0
            }
        }
    }
}

/// Remove the value stored under `key`.
pub fn clear(key: &str, target: &Target) {
    match target {
        Target::This => ffi_clear(key),
        Target::Delegate { contract, instance } => {
            ffi_clear_delegate(key, &delegate_key(contract, instance))
        }
    }
}

fn parse_state_pairs(raw: &[u8]) -> Vec<(String, String)> {
    const MAX_SCAN_BYTES: usize = 4 * 1024 * 1024;
    const MAX_SCAN_FIELDS: usize = 2 * 1024;
    assert!(raw.len() <= MAX_SCAN_BYTES, "kal-sc: state scan exceeds 4 MiB");
    let header = raw.get(..4).expect("kal-sc: truncated state scan count");
    let fields = u32::from_le_bytes(header.try_into().unwrap()) as usize;
    assert!(
        fields <= MAX_SCAN_FIELDS && fields % 2 == 0,
        "kal-sc: invalid state scan field count"
    );
    // The shared vector decoder requires exact consumption and valid UTF-8.
    // Framing bytes themselves are binary; never decode the whole frame as text.
    let mut values = crate::call_codec::decode_results(raw).into_iter();
    let mut pairs = Vec::with_capacity(fields / 2);
    while let Some(key) = values.next() {
        pairs.push((key, values.next().expect("kal-sc: missing state scan value")));
    }
    pairs
}

fn ffi_list_self() -> Vec<u8> {
    crate::output::read_output(|| unsafe { ffi::current_get_all_states() })
}

fn ffi_list_self_prefix(prefix: &str) -> Vec<u8> {
    let prefix_pointer = prefix.as_bytes().as_ptr();
    let prefix_length = prefix.len() as i32;
    crate::output::read_output(|| unsafe {
        ffi::current_get_all_states_by_prefix(prefix_pointer, prefix_length)
    })
}

/// List all key-value pairs in a contract's state.
/// Returns a vec of `(key, value)` string pairs.
pub fn list(target: &Target) -> Vec<(String, String)> {
    let raw = match target {
        Target::This => ffi_list_self(),
        Target::Delegate { contract, instance } => {
            let full_contract = delegate_key(contract, instance);
            let contract_pointer = full_contract.as_bytes().as_ptr();
            let contract_length = full_contract.len() as i32;
            let buffer = crate::output::read_output(|| unsafe {
                ffi::get_all_states(contract_pointer, contract_length)
            });
            buffer
        }
    };
    parse_state_pairs(&raw)
}

/// List all key-value pairs in a contract's state whose keys start with `prefix`.
/// Returns a vec of `(key, value)` string pairs.
pub fn list_prefix(prefix: &str, target: &Target) -> Vec<(String, String)> {
    let raw = match target {
        Target::This => ffi_list_self_prefix(prefix),
        Target::Delegate { contract, instance } => {
            let full_contract = delegate_key(contract, instance);
            let contract_pointer = full_contract.as_bytes().as_ptr();
            let contract_length = full_contract.len() as i32;
            let prefix_pointer = prefix.as_bytes().as_ptr();
            let prefix_length = prefix.len() as i32;
            let buffer = crate::output::read_output(|| unsafe {
                ffi::get_all_states_by_prefix(
                    contract_pointer,
                    contract_length,
                    prefix_pointer,
                    prefix_length,
                )
            });
            buffer
        }
    };
    parse_state_pairs(&raw)
}

#[cfg(test)]
mod tests {
    use super::parse_state_pairs;
    use std::panic::catch_unwind;

    fn frame(fields: &[&[u8]]) -> Vec<u8> {
        let mut bytes = (fields.len() as u32).to_le_bytes().to_vec();
        for field in fields {
            bytes.extend_from_slice(&(field.len() as u32).to_le_bytes());
            bytes.extend_from_slice(field);
        }
        bytes
    }

    #[test]
    fn preserves_state_pair_boundaries_and_text_bytes() {
        let fields: &[&[u8]] = &[b"a\nb", b"line1\nline2", b"nul\0key", b"", b"utf8", "λ🙂".as_bytes()];
        let pairs = parse_state_pairs(&frame(fields));
        assert_eq!(pairs, vec![
            ("a\nb".to_owned(), "line1\nline2".to_owned()),
            ("nul\0key".to_owned(), String::new()),
            ("utf8".to_owned(), "λ🙂".to_owned()),
        ]);
        assert_ne!(frame(&[b"a", b"b\nc\nd"]), frame(&[b"a", b"b", b"c", b"d"]));
        assert!(parse_state_pairs(&frame(&[])).is_empty());
    }

    #[test]
    fn rejects_malformed_state_frames() {
        let valid = frame(&[b"key", b"value"]);
        for end in 0..valid.len() {
            assert!(catch_unwind(|| parse_state_pairs(&valid[..end])).is_err());
        }
        let mut trailing = valid.clone();
        trailing.push(0);
        let mut oversized_length = valid;
        oversized_length[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        for invalid in [
            trailing,
            oversized_length,
            frame(&[b"orphan"]),
            u32::MAX.to_le_bytes().to_vec(),
            frame(&[b"key", &[0xff]]),
            frame(&[&[0xff], b"value"]),
        ] {
            assert!(catch_unwind(|| parse_state_pairs(&invalid)).is_err());
        }
    }

    #[test]
    fn enforces_state_scan_row_and_complete_frame_limits() {
        let fields = vec![b"".as_slice(); 2048];
        assert_eq!(parse_state_pairs(&frame(&fields)).len(), 1024);
        assert!(catch_unwind(|| parse_state_pairs(&frame(&vec![b"".as_slice(); 2050]))).is_err());
        let value = vec![b'v'; 4 * 1024 * 1024 - 13];
        let exact = frame(&[b"k", &value]);
        assert_eq!(exact.len(), 4 * 1024 * 1024);
        assert_eq!(parse_state_pairs(&exact)[0].1.len(), value.len());
        let mut over = exact;
        over.push(b'v');
        assert!(catch_unwind(|| parse_state_pairs(&over)).is_err());
    }
}
