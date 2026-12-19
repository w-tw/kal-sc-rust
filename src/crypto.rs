use crate::ffi;

fn ffi_hash(data: &[u8], hash_type: &str) -> String {
    let data_pointer = data.as_ptr();
    let data_length = data.len() as i32;
    let buffer = crate::output::read_output(|| unsafe {
        ffi::hash(
            data_pointer,
            data_length,
            hash_type.as_ptr(),
            hash_type.len() as i32,
        )
    });
    String::from_utf8(buffer).unwrap()
}

/// SHA-256 hash of the input data.
pub fn sha256(data: &[u8]) -> String {
    ffi_hash(data, "sha256")
}

/// SHA-512 hash of the input data.
pub fn sha512(data: &[u8]) -> String {
    ffi_hash(data, "sha512")
}

/// Blake3 hash of the input data at the specified bit length.
pub fn blake3(data: &[u8], length: Blake3Length) -> String {
    let hash_type = match length {
        Blake3Length::Bits256 => "blake3_256",
        Blake3Length::Bits512 => "blake3_512",
        Blake3Length::Bits1024 => "blake3_1024",
        Blake3Length::Bits2048 => "blake3_2048",
        Blake3Length::Bits4096 => "blake3_4096",
        Blake3Length::Bits9001 => "blake3_9001",
    };
    ffi_hash(data, hash_type)
}

/// SHAKE hash of the input data at the specified bit length.
pub fn shake(data: &[u8], length: ShakeLength) -> String {
    let hash_type = match length {
        ShakeLength::Bits1024 => "shake_1024",
        ShakeLength::Bits2048 => "shake_2048",
        ShakeLength::Bits4096 => "shake_4096",
    };
    ffi_hash(data, hash_type)
}

/// Maximum number of witnesses accepted by `verify_multisig` (`auth_resources::max_verifications`).
pub const MAX_MULTISIG_WITNESSES: usize = 128;

/// Maximum summed CPU verification weight accepted by `verify_multisig`
/// (`auth_resources::max_cpu_verification_weight`).
pub const MAX_MULTISIG_CPU_WEIGHT: u32 = 128;

/// Maximum serialized witness payload size in bytes accepted by `verify_multisig`
/// (`auth_resources::max_auth_bytes`).
pub const MAX_MULTISIG_AUTH_BYTES: usize = 512 * 1024;

/// Maximum Base58-encoded wallet address length accepted by signature verification host calls
/// (`kal_wallet_address::MAX_QUERY_ENCODED_ADDRESS_BYTES`).
pub const MAX_QUERY_ENCODED_ADDRESS_BYTES: usize = 1126 * 138 / 100 + 1;

/// Maximum raw signature length in bytes across all supported [`KeyAlgorithm`] variants
/// (`pqc_wallet::kMaxSignatureBytes`).
pub const MAX_SIGNATURE_BYTES: usize = 29792;

/// Post-quantum signature algorithms supported by the Kalvora validator (`kal_txn::KeyAlgorithm`).
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum KeyAlgorithm {
    FnDsa512 = 1,
    FnDsa1024 = 2,
    MlDsa44 = 3,
    MlDsa65 = 4,
    MlDsa87 = 5,
    SlhDsaSha2_128s = 6,
    SlhDsaSha2_192s = 7,
    SlhDsaSha2_128f = 8,
    SlhDsaSha2_256s = 9,
}

impl KeyAlgorithm {
    /// All supported algorithms in wire-ID order (`1..=9`).
    pub const ALL: [Self; 9] = [
        Self::FnDsa512,
        Self::FnDsa1024,
        Self::MlDsa44,
        Self::MlDsa65,
        Self::MlDsa87,
        Self::SlhDsaSha2_128s,
        Self::SlhDsaSha2_192s,
        Self::SlhDsaSha2_128f,
        Self::SlhDsaSha2_256s,
    ];

    /// Numeric protobuf / host-ABI algorithm identifier (`1..=9`).
    pub const fn id(self) -> i32 {
        self as i32
    }

    /// Convert a numeric protobuf / host-ABI algorithm identifier into a [`KeyAlgorithm`].
    pub const fn from_id(id: i32) -> Option<Self> {
        match id {
            1 => Some(Self::FnDsa512),
            2 => Some(Self::FnDsa1024),
            3 => Some(Self::MlDsa44),
            4 => Some(Self::MlDsa65),
            5 => Some(Self::MlDsa87),
            6 => Some(Self::SlhDsaSha2_128s),
            7 => Some(Self::SlhDsaSha2_192s),
            8 => Some(Self::SlhDsaSha2_128f),
            9 => Some(Self::SlhDsaSha2_256s),
            _ => None,
        }
    }

    /// Canonical protobuf enum name (e.g. `"FN_DSA_512"`, `"ML_DSA_65"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FnDsa512 => "FN_DSA_512",
            Self::FnDsa1024 => "FN_DSA_1024",
            Self::MlDsa44 => "ML_DSA_44",
            Self::MlDsa65 => "ML_DSA_65",
            Self::MlDsa87 => "ML_DSA_87",
            Self::SlhDsaSha2_128s => "SLH_DSA_SHA2_128S",
            Self::SlhDsaSha2_192s => "SLH_DSA_SHA2_192S",
            Self::SlhDsaSha2_128f => "SLH_DSA_SHA2_128F",
            Self::SlhDsaSha2_256s => "SLH_DSA_SHA2_256S",
        }
    }

    /// Exact canonical raw public key length in bytes.
    pub const fn public_key_len(self) -> usize {
        match self {
            Self::FnDsa512 => 897,
            Self::FnDsa1024 => 1793,
            Self::MlDsa44 => 1312,
            Self::MlDsa65 => 1952,
            Self::MlDsa87 => 2592,
            Self::SlhDsaSha2_128s => 32,
            Self::SlhDsaSha2_192s => 48,
            Self::SlhDsaSha2_128f => 32,
            Self::SlhDsaSha2_256s => 64,
        }
    }

    /// Exact canonical raw signature length in bytes.
    pub const fn signature_len(self) -> usize {
        match self {
            Self::FnDsa512 => 666,
            Self::FnDsa1024 => 1280,
            Self::MlDsa44 => 2420,
            Self::MlDsa65 => 3309,
            Self::MlDsa87 => 4627,
            Self::SlhDsaSha2_128s => 7856,
            Self::SlhDsaSha2_192s => 16224,
            Self::SlhDsaSha2_128f => 17088,
            Self::SlhDsaSha2_256s => 29792,
        }
    }

    /// Calibrated single-core verification CPU weight used by multisig resource bounds.
    pub const fn cpu_weight(self) -> u32 {
        match self {
            Self::FnDsa512 => 1,
            Self::FnDsa1024 => 3,
            Self::MlDsa44 => 1,
            Self::MlDsa65 => 2,
            Self::MlDsa87 => 2,
            Self::SlhDsaSha2_128s => 14,
            Self::SlhDsaSha2_192s => 16,
            Self::SlhDsaSha2_128f => 35,
            Self::SlhDsaSha2_256s => 26,
        }
    }
}

/// A single member witness for [`encode_multisig_witnesses`] and [`verify_multisig`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MultisigWitness {
    /// Member wallet address: either canonical raw bytes (`32/64/128/256/512` bytes,
    /// or `1126` bytes with the low 7 bits (`0x7f`) of the last byte cleared, i.e.
    /// last byte `0x00` or `0x80`) or UTF-8 Base58 encoding.
    pub address: Vec<u8>,
    /// Algorithm used to produce `signature`.
    pub algorithm: KeyAlgorithm,
    /// Raw binary signature bytes (must have length `algorithm.signature_len()`).
    /// Unlike [`verify_signature_v2`], `verify_multisig` does not accept hex signatures.
    pub signature: Vec<u8>,
}

impl MultisigWitness {
    /// Construct a new [`MultisigWitness`].
    pub fn new(
        address: impl Into<Vec<u8>>,
        algorithm: KeyAlgorithm,
        signature: impl Into<Vec<u8>>,
    ) -> Self {
        Self {
            address: address.into(),
            algorithm,
            signature: signature.into(),
        }
    }
}

fn is_valid_raw_address(addr: &[u8]) -> bool {
    matches!(addr.len(), 32 | 64 | 128 | 256 | 512)
        || (addr.len() == 1126 && (addr[1125] & 0x7f) == 0)
}

/// Encode multisig witnesses into the exact little-endian wire format expected by
/// `native_functions_v2::verify_multisig`:
///
/// `u32_le(count) || [u32_le(addr_len) || addr || u32_le(algo_id) || u32_le(sig_len) || sig]...`
///
/// Enforces the validator's structural and resource limits before sending the payload:
/// - `1 <= witnesses.len() <= 128` ([`MAX_MULTISIG_WITNESSES`])
/// - `1 <= addr.len() <= 1554` ([`MAX_QUERY_ENCODED_ADDRESS_BYTES`])
/// - `addr` must be either a canonical raw address (`32/64/128/256/512` bytes, or `1126`
///   bytes with the low 7 bits (`0x7f`) of the last byte cleared, i.e. last byte `0x00`
///   or `0x80`) or valid UTF-8 (for Base58 addresses).
///   Note: the validator matches canonical raw widths first, so any 32/64/128/256/512-byte
///   slice is interpreted as raw bytes.
/// - `signature.len() == algorithm.signature_len()` (raw binary bytes only, no hex).
/// - Summed `algorithm.cpu_weight() <= 128` ([`MAX_MULTISIG_CPU_WEIGHT`]).
/// - Total encoded length `<= 524_288` bytes ([`MAX_MULTISIG_AUTH_BYTES`]).
///
/// # Ordering requirement
///
/// The validator requires witnesses to be **strictly ascending** by their *decoded raw*
/// member address (unsigned lexicographic byte order) with no duplicates. When consecutive
/// witnesses both use canonical raw addresses, this function enforces that ordering directly.
/// Callers supplying Base58-encoded addresses must pre-sort them by decoded raw bytes.
pub fn encode_multisig_witnesses(witnesses: &[MultisigWitness]) -> Result<Vec<u8>, &'static str> {
    if witnesses.is_empty() {
        return Err("multisig requires at least one witness");
    }
    if witnesses.len() > MAX_MULTISIG_WITNESSES {
        return Err("multisig witness count exceeds maximum (128)");
    }

    let mut total_cpu_weight: u32 = 0;
    let mut total_len: usize = 4;
    let mut prev_raw: Option<&[u8]> = None;

    for w in witnesses {
        let addr = w.address.as_slice();
        if addr.is_empty() || addr.len() > MAX_QUERY_ENCODED_ADDRESS_BYTES {
            return Err("multisig witness address length out of bounds");
        }
        let is_raw = is_valid_raw_address(addr);
        if !is_raw && std::str::from_utf8(addr).is_err() {
            return Err("multisig witness address must be canonical raw bytes or UTF-8 Base58");
        }
        if let Some(prev) = prev_raw {
            if is_raw && prev >= addr {
                return Err("multisig witnesses must be strictly ascending by raw address with no duplicates");
            }
        }
        prev_raw = if is_raw { Some(addr) } else { None };

        let expected_sig_len = w.algorithm.signature_len();
        if w.signature.len() != expected_sig_len {
            return Err("multisig witness signature length does not match algorithm");
        }

        total_cpu_weight = total_cpu_weight
            .checked_add(w.algorithm.cpu_weight())
            .filter(|&sum| sum <= MAX_MULTISIG_CPU_WEIGHT)
            .ok_or("multisig total CPU verification weight exceeds maximum (128)")?;

        let entry_len = 4usize
            .checked_add(addr.len())
            .and_then(|n| n.checked_add(4))
            .and_then(|n| n.checked_add(4))
            .and_then(|n| n.checked_add(w.signature.len()))
            .ok_or("multisig payload length overflow")?;
        total_len = total_len
            .checked_add(entry_len)
            .filter(|&n| n <= MAX_MULTISIG_AUTH_BYTES)
            .ok_or("multisig payload exceeds maximum size (512 KiB)")?;
    }

    let mut out = Vec::with_capacity(total_len);
    out.extend_from_slice(&(witnesses.len() as u32).to_le_bytes());
    for w in witnesses {
        out.extend_from_slice(&(w.address.len() as u32).to_le_bytes());
        out.extend_from_slice(&w.address);
        out.extend_from_slice(&(w.algorithm.id() as u32).to_le_bytes());
        out.extend_from_slice(&(w.signature.len() as u32).to_le_bytes());
        out.extend_from_slice(&w.signature);
    }
    debug_assert_eq!(out.len(), total_len);
    Ok(out)
}

/// Verify a legacy Falcon signature against a hex-encoded message and Base58-encoded
/// wallet address.
///
/// Legacy behavior in current validators:
/// - Checks only the `FN_DSA_512` and `FN_DSA_1024` slots in the wallet registry
///   (does not support ML-DSA, SLH-DSA, or multisig accounts).
/// - Expects a Base58-encoded wallet address, a Base58-encoded signature, and a
///   hex-encoded message string.
/// - Returns `false` if the selected algorithm has been retired via `retired_algos`.
///
/// Prefer [`verify_signature_v2`] for all 9 PQC algorithms and raw message/signature
/// inputs, or [`verify_multisig`] for multisig policy verification.
pub fn verify_signature(message: &str, signature: &str, public_key: &str) -> bool {
    let message_pointer = message.as_bytes().as_ptr();
    let message_length = message.len() as i32;
    let signature_pointer = signature.as_bytes().as_ptr();
    let signature_length = signature.len() as i32;
    let public_key_pointer = public_key.as_bytes().as_ptr();
    let public_key_length = public_key.len() as i32;
    let buffer = crate::output::read_output(|| unsafe {
        ffi::verify_signature(
            message_pointer,
            message_length,
            signature_pointer,
            signature_length,
            public_key_pointer,
            public_key_length,
        )
    });
    String::from_utf8(buffer).unwrap() == "true"
}

/// Verify a signature against a registered wallet address for any supported
/// PQC [`KeyAlgorithm`] (`1..=9`) via `native_functions_v2::verify_signature_v2`.
///
/// Unlike legacy [`verify_signature`]:
/// - Supports all 9 PQC schemes (FN-DSA, ML-DSA, SLH-DSA).
/// - Takes raw `message` bytes (not hex-encoded).
/// - Accepts either exact raw binary signature bytes (`algorithm.signature_len()`)
///   or exact hex encoding (`2 * algorithm.signature_len()` ASCII hex bytes).
/// - Returns `false` if the algorithm is retired via `retired_algos`, if the
///   wallet record does not exist, or if no key is registered in that slot.
/// - Does not verify multisig accounts (use [`verify_multisig`] instead).
///
/// **Validator quirk:** the host treats `address` as raw bytes *only* when
/// `address.len() == 32`. Wider canonical raw addresses (`64/128/256/512/1126` bytes)
/// are Base58-decoded by the host and must be passed Base58-encoded.
///
/// Empty `address`, `message`, or `signature`, or inputs exceeding host bounds
/// (`address.len() > 1554`, `signature.len() > 59584`), trap execution.
pub fn verify_signature_v2(
    address: &[u8],
    algorithm: KeyAlgorithm,
    message: &[u8],
    signature: &[u8],
) -> bool {
    let buffer = crate::output::read_output(|| unsafe {
        ffi::verify_signature_v2(
            address.as_ptr(),
            address.len() as i32,
            algorithm.id(),
            message.as_ptr(),
            message.len() as i32,
            signature.as_ptr(),
            signature.len() as i32,
        )
    });
    buffer == b"true"
}

/// Verify a multisig policy threshold against a registered multisig wallet address
/// via `native_functions_v2::verify_multisig`.
///
/// `address` may be either a canonical raw address (`32/64/128/256/512` bytes, or
/// `1126` bytes with the low 7 bits (`0x7f`) of the last byte cleared, i.e. last byte
/// `0x00` or `0x80`) or its UTF-8 Base58 encoding.
/// `message` is raw bytes (not hex-encoded).
///
/// `witnesses_payload` must use the framed layout produced by
/// [`encode_multisig_witnesses`].
///
/// Returns `false` for malformed framing, non-raw (e.g. hex) signatures,
/// unsupported or retired algorithms, duplicate/unsorted/non-member witnesses,
/// exceeding witness or CPU-weight limits (`128` witnesses / `128` weight),
/// invalid signatures, or an unsatisfied multisig policy.
///
/// Empty `address` or `message`, `address.len() > 1554`,
/// `witnesses_payload.len() < 4`, or `witnesses_payload.len() > 524_288`
/// (512 KiB) trap execution.
pub fn verify_multisig(address: &[u8], message: &[u8], witnesses_payload: &[u8]) -> bool {
    let buffer = crate::output::read_output(|| unsafe {
        ffi::verify_multisig(
            address.as_ptr(),
            address.len() as i32,
            message.as_ptr(),
            message.len() as i32,
            witnesses_payload.as_ptr(),
            witnesses_payload.len() as i32,
        )
    });
    buffer == b"true"
}

#[derive(Debug, Clone, Copy)]
pub enum Blake3Length {
    Bits256,
    Bits512,
    Bits1024,
    Bits2048,
    Bits4096,
    Bits9001,
}

#[derive(Debug, Clone, Copy)]
pub enum ShakeLength {
    Bits1024,
    Bits2048,
    Bits4096,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_u32_le(bytes: &[u8], offset: &mut usize) -> u32 {
        let arr: [u8; 4] = bytes[*offset..*offset + 4].try_into().unwrap();
        *offset += 4;
        u32::from_le_bytes(arr)
    }

    #[test]
    fn key_algorithm_round_trip_and_constants() {
        let expected = [
            (KeyAlgorithm::FnDsa512, 1, "FN_DSA_512", 897, 666, 1),
            (KeyAlgorithm::FnDsa1024, 2, "FN_DSA_1024", 1793, 1280, 3),
            (KeyAlgorithm::MlDsa44, 3, "ML_DSA_44", 1312, 2420, 1),
            (KeyAlgorithm::MlDsa65, 4, "ML_DSA_65", 1952, 3309, 2),
            (KeyAlgorithm::MlDsa87, 5, "ML_DSA_87", 2592, 4627, 2),
            (KeyAlgorithm::SlhDsaSha2_128s, 6, "SLH_DSA_SHA2_128S", 32, 7856, 14),
            (KeyAlgorithm::SlhDsaSha2_192s, 7, "SLH_DSA_SHA2_192S", 48, 16224, 16),
            (KeyAlgorithm::SlhDsaSha2_128f, 8, "SLH_DSA_SHA2_128F", 32, 17088, 35),
            (KeyAlgorithm::SlhDsaSha2_256s, 9, "SLH_DSA_SHA2_256S", 64, 29792, 26),
        ];

        assert_eq!(KeyAlgorithm::ALL.len(), expected.len());
        for (i, &(algo, id, name, pk_len, sig_len, weight)) in expected.iter().enumerate() {
            assert_eq!(KeyAlgorithm::ALL[i], algo);
            assert_eq!(algo.id(), id);
            assert_eq!(KeyAlgorithm::from_id(id), Some(algo));
            assert_eq!(algo.as_str(), name);
            assert_eq!(algo.public_key_len(), pk_len);
            assert_eq!(algo.signature_len(), sig_len);
            assert_eq!(algo.cpu_weight(), weight);
        }

        for invalid in [i32::MIN, -1, 0, 10, 100, i32::MAX] {
            assert_eq!(KeyAlgorithm::from_id(invalid), None);
        }
        assert_eq!(MAX_QUERY_ENCODED_ADDRESS_BYTES, 1554);
        assert_eq!(MAX_SIGNATURE_BYTES, 29792);
        assert_eq!(MAX_MULTISIG_WITNESSES, 128);
        assert_eq!(MAX_MULTISIG_CPU_WEIGHT, 128);
        assert_eq!(MAX_MULTISIG_AUTH_BYTES, 512 * 1024);
    }

    #[test]
    fn encode_multisig_single_and_multiple_framing() {
        let addr_a = vec![0x01u8; 32];
        let mut addr_b = vec![0x02u8; 32];
        addr_b[31] = 0x7f;
        let sig_a = vec![0xaau8; KeyAlgorithm::FnDsa512.signature_len()];
        let sig_b = vec![0xbbu8; KeyAlgorithm::MlDsa44.signature_len()];

        let single = encode_multisig_witnesses(&[MultisigWitness::new(
            addr_a.clone(),
            KeyAlgorithm::FnDsa512,
            sig_a.clone(),
        )])
        .unwrap();

        let mut expected_single = Vec::new();
        expected_single.extend_from_slice(&1u32.to_le_bytes());
        expected_single.extend_from_slice(&(addr_a.len() as u32).to_le_bytes());
        expected_single.extend_from_slice(&addr_a);
        expected_single.extend_from_slice(&1u32.to_le_bytes());
        expected_single.extend_from_slice(&(sig_a.len() as u32).to_le_bytes());
        expected_single.extend_from_slice(&sig_a);
        assert_eq!(single, expected_single);

        let multi = encode_multisig_witnesses(&[
            MultisigWitness::new(addr_a.clone(), KeyAlgorithm::FnDsa512, sig_a.clone()),
            MultisigWitness::new(addr_b.clone(), KeyAlgorithm::MlDsa44, sig_b.clone()),
        ])
        .unwrap();

        let mut off = 0;
        assert_eq!(read_u32_le(&multi, &mut off), 2);

        let len0 = read_u32_le(&multi, &mut off) as usize;
        assert_eq!(&multi[off..off + len0], addr_a.as_slice());
        off += len0;
        assert_eq!(read_u32_le(&multi, &mut off), KeyAlgorithm::FnDsa512.id() as u32);
        let slen0 = read_u32_le(&multi, &mut off) as usize;
        assert_eq!(&multi[off..off + slen0], sig_a.as_slice());
        off += slen0;

        let len1 = read_u32_le(&multi, &mut off) as usize;
        assert_eq!(&multi[off..off + len1], addr_b.as_slice());
        off += len1;
        assert_eq!(read_u32_le(&multi, &mut off), KeyAlgorithm::MlDsa44.id() as u32);
        let slen1 = read_u32_le(&multi, &mut off) as usize;
        assert_eq!(&multi[off..off + slen1], sig_b.as_slice());
        off += slen1;
        assert_eq!(off, multi.len());
    }

    #[test]
    fn encode_multisig_accepts_base58_and_1126_raw_address() {
        let mut raw_1126 = vec![0x11u8; 1126];
        raw_1126[1125] = 0x80; // low 7 bits (0x7f) cleared -> valid canonical 1126-byte address
        let sig = vec![0x55u8; KeyAlgorithm::FnDsa512.signature_len()];

        let encoded = encode_multisig_witnesses(&[
            MultisigWitness::new(raw_1126, KeyAlgorithm::FnDsa512, sig.clone()),
            MultisigWitness::new(
                b"4Yg2ZeYrzMjVBXvU2YWtuZ7CzWR9atnQCD35TQj1kKcH".to_vec(),
                KeyAlgorithm::FnDsa512,
                sig.clone(),
            ),
        ]);
        assert!(encoded.is_ok());

        // Low 7 bits (0x7f) non-zero on byte 1125 -> invalid raw address AND invalid UTF-8
        let mut bad_1126 = vec![0x11u8; 1126];
        bad_1126[1125] = 0x81;
        assert!(encode_multisig_witnesses(&[MultisigWitness::new(
            bad_1126,
            KeyAlgorithm::FnDsa512,
            sig,
        )])
        .is_err());
    }

    #[test]
    fn encode_multisig_rejects_invalid_inputs_and_limits() {
        let sig_512 = vec![0u8; KeyAlgorithm::FnDsa512.signature_len()];

        // Empty witness list
        assert!(encode_multisig_witnesses(&[]).is_err());

        // Empty / oversized address
        assert!(encode_multisig_witnesses(&[MultisigWitness::new(
            vec![],
            KeyAlgorithm::FnDsa512,
            sig_512.clone(),
        )])
        .is_err());
        assert!(encode_multisig_witnesses(&[MultisigWitness::new(
            vec![b'1'; MAX_QUERY_ENCODED_ADDRESS_BYTES + 1],
            KeyAlgorithm::FnDsa512,
            sig_512.clone(),
        )])
        .is_err());

        // Wrong signature length (including hex length)
        assert!(encode_multisig_witnesses(&[MultisigWitness::new(
            vec![1u8; 32],
            KeyAlgorithm::FnDsa512,
            vec![0u8; KeyAlgorithm::FnDsa512.signature_len() - 1],
        )])
        .is_err());
        assert!(encode_multisig_witnesses(&[MultisigWitness::new(
            vec![1u8; 32],
            KeyAlgorithm::FnDsa512,
            vec![b'a'; KeyAlgorithm::FnDsa512.signature_len() * 2],
        )])
        .is_err());

        // Non-UTF-8 non-canonical-length address
        assert!(encode_multisig_witnesses(&[MultisigWitness::new(
            vec![0xffu8; 17],
            KeyAlgorithm::FnDsa512,
            sig_512.clone(),
        )])
        .is_err());

        // Duplicate and unsorted raw addresses
        let mut a = vec![0u8; 32];
        a[0] = 1;
        let mut b = vec![0u8; 32];
        b[0] = 2;
        assert!(encode_multisig_witnesses(&[
            MultisigWitness::new(a.clone(), KeyAlgorithm::FnDsa512, sig_512.clone()),
            MultisigWitness::new(a.clone(), KeyAlgorithm::FnDsa512, sig_512.clone()),
        ])
        .is_err());
        assert!(encode_multisig_witnesses(&[
            MultisigWitness::new(b, KeyAlgorithm::FnDsa512, sig_512.clone()),
            MultisigWitness::new(a, KeyAlgorithm::FnDsa512, sig_512.clone()),
        ])
        .is_err());

        // Exactly 128 witnesses (weight 1 each, < 512 KiB) succeeds
        let mut exact_128 = Vec::with_capacity(MAX_MULTISIG_WITNESSES);
        for i in 0..MAX_MULTISIG_WITNESSES {
            let mut addr = [0u8; 32];
            addr[31] = i as u8;
            exact_128.push(MultisigWitness::new(
                addr.to_vec(),
                KeyAlgorithm::FnDsa512,
                sig_512.clone(),
            ));
        }
        assert!(encode_multisig_witnesses(&exact_128).is_ok());

        // 129 witnesses rejected
        let mut over_128 = exact_128;
        let mut addr_128 = [0u8; 32];
        addr_128[31] = 128;
        over_128.push(MultisigWitness::new(
            addr_128.to_vec(),
            KeyAlgorithm::FnDsa512,
            sig_512.clone(),
        ));
        assert!(encode_multisig_witnesses(&over_128).is_err());

        // CPU weight limit: 4 * SlhDsaSha2_128f (4 * 35 = 140 > 128) rejected
        let sig_128f = vec![0u8; KeyAlgorithm::SlhDsaSha2_128f.signature_len()];
        let over_weight: Vec<_> = (0u8..4)
            .map(|i| {
                let mut addr = [0u8; 32];
                addr[0] = i;
                MultisigWitness::new(addr.to_vec(), KeyAlgorithm::SlhDsaSha2_128f, sig_128f.clone())
            })
            .collect();
        assert!(encode_multisig_witnesses(&over_weight).is_err());

        // Byte limit: 114 * MlDsa87 (weight 228 > 128) — test with weight-safe MlDsa87?
        // Max bytes with weight <= 128: 64 * MlDsa87 = 64 * (4 + 32 + 4 + 4 + 4627) = 298_944 < 512 KiB.
        // Actually any valid witness list with weight <= 128 and 1554-byte addrs:
        // 128 * (4 + 1554 + 4 + 4 + 2420) = 510_208 < 524_288.
        // Check weight-exact 128 passes: 4 * SlhDsaSha2_192s (64) + 2 * SlhDsaSha2_256s (52) + 6 * MlDsa65 (12) = 128
        let mut exact_weight = Vec::new();
        for i in 0u8..4 {
            let mut addr = [0u8; 32];
            addr[0] = i;
            exact_weight.push(MultisigWitness::new(
                addr.to_vec(),
                KeyAlgorithm::SlhDsaSha2_192s,
                vec![0u8; KeyAlgorithm::SlhDsaSha2_192s.signature_len()],
            ));
        }
        for i in 4u8..6 {
            let mut addr = [0u8; 32];
            addr[0] = i;
            exact_weight.push(MultisigWitness::new(
                addr.to_vec(),
                KeyAlgorithm::SlhDsaSha2_256s,
                vec![0u8; KeyAlgorithm::SlhDsaSha2_256s.signature_len()],
            ));
        }
        for i in 6u8..12 {
            let mut addr = [0u8; 32];
            addr[0] = i;
            exact_weight.push(MultisigWitness::new(
                addr.to_vec(),
                KeyAlgorithm::MlDsa65,
                vec![0u8; KeyAlgorithm::MlDsa65.signature_len()],
            ));
        }
        assert!(encode_multisig_witnesses(&exact_weight).is_ok());
    }

    #[test]
    fn host_wrappers_have_expected_signatures() {
        // Non-wasm stubs are `extern "C"` functions that panic, which aborts under
        // Rust 1.81+ (`panic_cannot_unwind`). Keep the MSRV-1.70-compatible stubs
        // untouched and assert the public wrapper signatures without unwinding them.
        let _: fn(&[u8], KeyAlgorithm, &[u8], &[u8]) -> bool = verify_signature_v2;
        let _: fn(&[u8], &[u8], &[u8]) -> bool = verify_multisig;
        let _: fn(&[MultisigWitness]) -> Result<Vec<u8>, &'static str> = encode_multisig_witnesses;
    }
}
