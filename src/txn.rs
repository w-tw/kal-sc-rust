use crate::base64;
use crate::ffi;
use crate::types::*;
use serde::Serialize;

// These domain markers precede the new positional Postcard layout. Ten 0xff
// bytes cannot begin a valid legacy u64/string-length varint.
const CONTRACT_V2_PREFIX: &[u8] = b"\xff\xff\xff\xff\xff\xff\xff\xff\xff\xffKAL-CONTRACT-V2";
const CONTRACT_UPDATE_V2_PREFIX: &[u8] = b"\xff\xff\xff\xff\xff\xff\xff\xff\xff\xffKAL-CONTRACT-UPDATE-V2";

fn serialize_native<T: Serialize>(txn: &T, prefix: &[u8]) -> String {
    let mut bytes = prefix.to_vec();
    bytes.extend(postcard::to_allocvec(txn).unwrap());
    base64::encode(&bytes)
}

fn serialize<T: Serialize>(txn: &T) -> String {
    let bytes = postcard::to_allocvec(txn).unwrap();
    base64::encode(&bytes)
}

pub(crate) fn send_to_network(network_txn: NetworkTXN) -> bool {
    let serialized = serialize(&network_txn);

    let buffer = crate::output::read_output(|| unsafe {
        ffi::submit_txn(serialized.as_bytes().as_ptr(), serialized.len() as i32)
    });

    match String::from_utf8(buffer) {
        Ok(res) => res.trim() == "OK",
        Err(_) => false,
    }
}

/// Submit a serialized [`NetworkTXN`] with an explicit contract-fee cap.
///
/// `fee_asset` is the expected fee asset contract ID and `max_fee` is the
/// maximum contract fee in that asset's raw units (`uint256` decimal string).
/// Contract-owned `CoinTXN` submissions that quote a different asset or exceed
/// `max_fee` are rejected with `ERROR: Contract fee not authorized`, causing
/// `SubmitTXN` to trap execution (`WasmEdge_Result_Terminate`). Invalid
/// `fee_asset` or non-`uint256` `max_fee` values also trap execution.
/// User-wallet (`TxnSender::User`) `CoinTXN`s retain their signed
/// per-execution allowance checks.
pub(crate) fn send_to_network_with_fee_limit(
    network_txn: NetworkTXN,
    fee_asset: &str,
    max_fee: &str,
) -> bool {
    let serialized = serialize(&network_txn);

    let buffer = crate::output::read_output(|| unsafe {
        ffi::submit_txn_with_fee_limit(
            serialized.as_bytes().as_ptr(),
            serialized.len() as i32,
            fee_asset.as_ptr(),
            fee_asset.len() as i32,
            max_fee.as_ptr(),
            max_fee.len() as i32,
        )
    });

    match String::from_utf8(buffer) {
        Ok(res) => res.trim() == "OK",
        Err(_) => false,
    }
}

pub fn contract_update(txn: &ContractUpdateTXN, sender: TxnSender) -> bool {
    send_to_network(NetworkTXN {
        txn_type: TransactionType::UpdateContractType,
        payload: serialize_native(txn, CONTRACT_UPDATE_V2_PREFIX),
        sender,
    })
}

pub fn contract(txn: &InstrumentContractTXN, sender: TxnSender) -> bool {
    send_to_network(NetworkTXN {
        txn_type: TransactionType::ContractTxnType,
        payload: serialize_native(txn, CONTRACT_V2_PREFIX),
        sender,
    })
}

pub fn coin(txn: &CoinTXN, sender: TxnSender) -> bool {
    send_to_network(NetworkTXN {
        txn_type: TransactionType::CoinType,
        payload: serialize(txn),
        sender,
    })
}

/// Submit a [`CoinTXN`] with an explicit contract-fee cap.
///
/// Required for fee-bearing `CoinTXN` submissions from contract-owned wallets;
/// legacy [`coin`] only permits zero-fee contract-owned transfers and traps on
/// denied fees. User-wallet (`TxnSender::User`) submissions retain their
/// signed per-execution allowance checks.
///
/// `fee_asset` is the expected fee asset contract ID and `max_fee` is the
/// maximum contract fee in that asset's raw units (`uint256` decimal string).
/// Invalid `fee_asset` or non-`uint256` `max_fee` values trap execution.
pub fn coin_with_fee_limit(
    txn: &CoinTXN,
    sender: TxnSender,
    fee_asset: &str,
    max_fee: &str,
) -> bool {
    send_to_network_with_fee_limit(
        NetworkTXN {
            txn_type: TransactionType::CoinType,
            payload: serialize(txn),
            sender,
        },
        fee_asset,
        max_fee,
    )
}

pub fn mint(txn: &MintTXN, sender: TxnSender) -> bool {
    send_to_network(NetworkTXN {
        txn_type: TransactionType::MintType,
        payload: serialize(txn),
        sender,
    })
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transaction_wire_numbers_keep_retired_holes() {
        let values = [
            TransactionType::UnknownType, TransactionType::CoinType,
            TransactionType::MintType, TransactionType::ItemMintType,
            TransactionType::ContractTxnType, TransactionType::VoteType,
            TransactionType::ProposalType, TransactionType::SmartContractType,
            TransactionType::SmartContractExecuteType, TransactionType::ExpenseRatioType,
            TransactionType::NftType, TransactionType::UpdateContractType,
            TransactionType::ValidatorRegistrationType, TransactionType::ValidatorHeartbeatType,
            TransactionType::ProposalResultType, TransactionType::DelegatedVotingType,
            TransactionType::RevokeType, TransactionType::ComplianceType,
            TransactionType::SbtBurnType, TransactionType::RequiredVersion,
            TransactionType::SmartContractInstantiateType, TransactionType::AllowanceType,
            TransactionType::ProposalCancelType,
        ];
        for value in values {
            let bytes = postcard::to_allocvec(&value).unwrap();
            assert_eq!(bytes, vec![value as u8]);
            assert_eq!(postcard::from_bytes::<TransactionType>(&bytes).unwrap(), value);
        }
        for number in [17u8, 18, 25] {
            assert!(postcard::from_bytes::<TransactionType>(&[number]).is_err());
        }
    }

    #[test]
    fn human_readable_transaction_names_remain_names() {
        use serde::Deserialize;
        use serde::de::value::{Error, StrDeserializer};
        assert_eq!(TransactionType::deserialize(StrDeserializer::<Error>::new("CoinType")).unwrap(),
                   TransactionType::CoinType);
        assert_eq!(TransactionType::deserialize(StrDeserializer::<Error>::new("ComplianceType")).unwrap(),
                   TransactionType::ComplianceType);
        for name in ["QuashType", "FastQuorumType", "", "25"] {
            assert!(TransactionType::deserialize(StrDeserializer::<Error>::new(name)).is_err());
        }

        struct NamedVariant;
        type Named = (&'static str, u32, &'static str);
        impl serde::Serializer for NamedVariant {
            type Ok = Named;
            type Error = Error;
            type SerializeSeq = serde::ser::Impossible<Named, Error>;
            type SerializeTuple = serde::ser::Impossible<Named, Error>;
            type SerializeTupleStruct = serde::ser::Impossible<Named, Error>;
            type SerializeTupleVariant = serde::ser::Impossible<Named, Error>;
            type SerializeMap = serde::ser::Impossible<Named, Error>;
            type SerializeStruct = serde::ser::Impossible<Named, Error>;
            type SerializeStructVariant = serde::ser::Impossible<Named, Error>;

            fn serialize_unit_variant(self, name: &'static str, index: u32, variant: &'static str) -> Result<Named, Error> {
                Ok((name, index, variant))
            }

            fn serialize_bool(self, _: bool) -> Result<Named, Error> { unreachable!() }
            fn serialize_i8(self, _: i8) -> Result<Named, Error> { unreachable!() }
            fn serialize_i16(self, _: i16) -> Result<Named, Error> { unreachable!() }
            fn serialize_i32(self, _: i32) -> Result<Named, Error> { unreachable!() }
            fn serialize_i64(self, _: i64) -> Result<Named, Error> { unreachable!() }
            fn serialize_u8(self, _: u8) -> Result<Named, Error> { unreachable!() }
            fn serialize_u16(self, _: u16) -> Result<Named, Error> { unreachable!() }
            fn serialize_u32(self, _: u32) -> Result<Named, Error> { unreachable!() }
            fn serialize_u64(self, _: u64) -> Result<Named, Error> { unreachable!() }
            fn serialize_f32(self, _: f32) -> Result<Named, Error> { unreachable!() }
            fn serialize_f64(self, _: f64) -> Result<Named, Error> { unreachable!() }
            fn serialize_char(self, _: char) -> Result<Named, Error> { unreachable!() }
            fn serialize_str(self, _: &str) -> Result<Named, Error> { unreachable!() }
            fn serialize_bytes(self, _: &[u8]) -> Result<Named, Error> { unreachable!() }
            fn serialize_none(self) -> Result<Named, Error> { unreachable!() }
            fn serialize_some<T: ?Sized + Serialize>(self, _: &T) -> Result<Named, Error> { unreachable!() }
            fn serialize_unit(self) -> Result<Named, Error> { unreachable!() }
            fn serialize_unit_struct(self, _: &'static str) -> Result<Named, Error> { unreachable!() }
            fn serialize_newtype_struct<T: ?Sized + Serialize>(self, _: &'static str, _: &T) -> Result<Named, Error> { unreachable!() }
            fn serialize_newtype_variant<T: ?Sized + Serialize>(self, _: &'static str, _: u32, _: &'static str, _: &T) -> Result<Named, Error> { unreachable!() }
            fn serialize_seq(self, _: Option<usize>) -> Result<Self::SerializeSeq, Error> { unreachable!() }
            fn serialize_tuple(self, _: usize) -> Result<Self::SerializeTuple, Error> { unreachable!() }
            fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Self::SerializeTupleStruct, Error> { unreachable!() }
            fn serialize_tuple_variant(self, _: &'static str, _: u32, _: &'static str, _: usize) -> Result<Self::SerializeTupleVariant, Error> { unreachable!() }
            fn serialize_map(self, _: Option<usize>) -> Result<Self::SerializeMap, Error> { unreachable!() }
            fn serialize_struct(self, _: &'static str, _: usize) -> Result<Self::SerializeStruct, Error> { unreachable!() }
            fn serialize_struct_variant(self, _: &'static str, _: u32, _: &'static str, _: usize) -> Result<Self::SerializeStructVariant, Error> { unreachable!() }
        }
        assert_eq!(TransactionType::CoinType.serialize(NamedVariant).unwrap(),
                   ("TransactionType", 1, "CoinType"));
        assert_eq!(TransactionType::ComplianceType.serialize(NamedVariant).unwrap(),
                   ("TransactionType", 19, "ComplianceType"));
    }

    #[test]
    fn restricted_key_new_layout_has_only_live_grants() {
        let key = RestrictedKey {
            update_contract: true, transfer: true, mint: true, vote: true,
            propose: true, compliance: true, expense_ratio: true, revoke: true,
            key_weight: 5, ..Default::default()
        };
        // 1-based PublicKey::Wallet("") ([1, 0]), retained inert global slot,
        // eight grants, key weight. No scheduling or cancellation slots occur
        // in this layout.
        assert_eq!(postcard::to_allocvec(&key).unwrap(),
                   vec![1, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 5]);
    }

    #[test]
    fn contract_update_v2_golden_payload() {
        let txn = ContractUpdateTXN {
            contract_id: "X".to_string(), contract_version: 1, ..Default::default()
        };
        let postcard_bytes = vec![1, b'X', 1, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(postcard::to_allocvec(&txn).unwrap(), postcard_bytes);
        let mut expected = CONTRACT_UPDATE_V2_PREFIX.to_vec();
        expected.extend(postcard_bytes);
        assert_eq!(base64::decode(&serialize_native(&txn, CONTRACT_UPDATE_V2_PREFIX)).unwrap(), expected);
        assert_ne!(serialize_native(&txn, CONTRACT_UPDATE_V2_PREFIX), serialize(&txn));
    }

    #[test]
    fn instrument_contract_v2_golden_payload() {
        let txn = InstrumentContractTXN {
            contract_version: 1, symbol: "S".to_string(), name: "N".to_string(),
            ..Default::default()
        };
        let postcard_bytes = vec![1, 1, b'S', 1, b'N', 0, 0, 0, 0, 0, 0,
                                  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(postcard::to_allocvec(&txn).unwrap(), postcard_bytes);
        let mut expected = CONTRACT_V2_PREFIX.to_vec();
        expected.extend(postcard_bytes);
        assert_eq!(base64::decode(&serialize_native(&txn, CONTRACT_V2_PREFIX)).unwrap(), expected);
        assert_ne!(serialize_native(&txn, CONTRACT_V2_PREFIX), serialize(&txn));
    }

    #[test]
    fn public_key_variants_golden_bytes_and_reject_invalid() {
        // Cross-checked against sc_base64.cpp::read_public_key (GrantIdentity 1..=4).
        let cases = [
            (1u8, PublicKey::Wallet("W".to_string()), b"W".as_slice()),
            (2u8, PublicKey::Governance("gov_X".to_string()), b"gov_X".as_slice()),
            (3u8, PublicKey::SmartContract("sc_c_1".to_string()), b"sc_c_1".as_slice()),
            (4u8, PublicKey::ParentContract("P".to_string()), b"P".as_slice()),
        ];
        for (tag, key, payload) in cases {
            let bytes = postcard::to_allocvec(&key).unwrap();
            assert_eq!(bytes[0], tag);
            let mut expected = vec![tag, payload.len() as u8];
            expected.extend_from_slice(payload);
            assert_eq!(bytes, expected);
            assert_eq!(postcard::from_bytes::<PublicKey>(&bytes).unwrap(), key);
        }
        assert!(postcard::from_bytes::<PublicKey>(&[0, 1, b'X']).is_err());
        assert!(postcard::from_bytes::<PublicKey>(&[5, 1, b'X']).is_err());
    }

    #[test]
    fn restricted_key_matches_validator_fixtures() {
        // Cross-checked against postcard_bounds_test.cpp (lines 488-492).
        let wallet_display = "1".repeat(32);
        let wallet_grant = RestrictedKey {
            public_key: PublicKey::Wallet(wallet_display.clone()),
            ..Default::default()
        };
        let mut expected_wallet = vec![1, 32];
        expected_wallet.extend_from_slice(wallet_display.as_bytes());
        expected_wallet.extend_from_slice(&[0; 10]);
        assert_eq!(postcard::to_allocvec(&wallet_grant).unwrap(), expected_wallet);

        // Cross-checked against granular_governance_native_identity_test.cpp::native_grant.
        let instance = "GranularNative_1";
        let sc_auth = format!("sc_{instance}");
        let sc_grant = RestrictedKey {
            public_key: PublicKey::SmartContract(sc_auth.clone()),
            update_contract: true,
            vote: true,
            key_weight: 1,
            ..Default::default()
        };
        let mut expected_sc = vec![3, sc_auth.len() as u8];
        expected_sc.extend_from_slice(sc_auth.as_bytes());
        expected_sc.extend_from_slice(&[0, 1, 0, 0, 1, 0, 0, 0, 0, 1]);
        assert_eq!(postcard::to_allocvec(&sc_grant).unwrap(), expected_sc);
    }

    #[test]
    fn governance_granular_voting_ratio_matches_validator_fixtures() {
        // Cross-checked against sc_base64.cpp::read_governance and
        // postcard_bounds_test.cpp::update_with_ratio_fixture.
        let mut update = ContractUpdateTXN {
            contract_id: "K".to_string(),
            contract_version: 1,
            governance: Some(Governance {
                governance_type: GovernanceType::Granular,
                regular_quorum: 5000,
                fast_quorum: None,
                voting_instrument: vec!["K".to_string()],
                threshold: 100,
                chicken_dinner: None,
                allow_multi: true,
                voting_period: None,
                allowed_proposal_instrument: vec!["K".to_string()],
                proposal_period: None,
                stage_length: vec![],
                start_timestamp: None,
                max_approved: None,
                voting_ratio: vec![VotingInstrumentRatio {
                    contract_id: "K".to_string(),
                    numerator: 1_000_000_000_000_000_000,
                    denominator: 1,
                }],
            }),
            ..Default::default()
        };
        let bytes = postcard::to_allocvec(&update).unwrap();
        let mut expected = vec![1, b'K', 1, 0, 1];
        // governance_type=5 (Granular), regular_quorum=5000 (varint [0x88, 0x27]),
        // fast_quorum=None, voting_instrument=["K"], threshold=100,
        // chicken_dinner=None, allow_multi=true, voting_period=None,
        // allowed_proposal_instrument=["K"], proposal_period=None,
        // stage_length=[], start_timestamp=None, max_approved=None,
        // voting_ratio=[("K", 1e18, 1)], remaining ContractUpdateTXN defaults.
        expected.extend_from_slice(&[5, 0x88, 0x27, 0, 1, 1, b'K', 100, 0, 1, 0, 1, 1, b'K', 0, 0, 0, 0, 1, 1, b'K']);
        expected.extend_from_slice(&[0x80, 0x80, 0x90, 0xbb, 0xba, 0xd6, 0xad, 0xf0, 0x0d]); // 1_000_000_000_000_000_000 (0x0de0_b6b3_a764_0000) LEB128 varint
        expected.extend_from_slice(&[1, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(bytes, expected);
        let decoded: ContractUpdateTXN = postcard::from_bytes(&bytes).unwrap();
        let gov = decoded.governance.unwrap();
        assert_eq!(gov.governance_type, GovernanceType::Granular);
        assert_eq!(gov.voting_ratio, update.governance.as_ref().unwrap().voting_ratio);

        // Also match update_with_ratio_fixture() (Adaptive=0, allow_multi=false).
        let gov_mut = update.governance.as_mut().unwrap();
        gov_mut.governance_type = GovernanceType::Adaptive;
        gov_mut.allow_multi = false;
        expected[5] = 0;
        expected[14] = 0;
        assert_eq!(postcard::to_allocvec(&update).unwrap(), expected);
    }

    #[test]
    fn instrument_contract_with_vanity_nonce_matches_validator_fixture() {
        // Cross-checked against postcard_bounds_test.cpp::contract_fixture.
        let txn = InstrumentContractTXN {
            contract_version: 1,
            symbol: "K".to_string(),
            name: "name".to_string(),
            contract_id: "K".to_string(),
            vanity_nonce: 300, // varint [0xac, 0x02]
            ..Default::default()
        };
        let mut expected = vec![
            1, 1, b'K', 4, b'n', b'a', b'm', b'e',
            0, 0, 0, 0, 0, 0, 0,
            1, b'K',
            0, 0, 0, 0, 0, 0, 0, 0,
            0xac, 0x02,
        ];
        assert_eq!(postcard::to_allocvec(&txn).unwrap(), expected);
        let mut prefixed = CONTRACT_V2_PREFIX.to_vec();
        prefixed.extend_from_slice(&expected);
        assert_eq!(base64::decode(&serialize_native(&txn, CONTRACT_V2_PREFIX)).unwrap(), prefixed);
        let decoded: InstrumentContractTXN = postcard::from_bytes(&expected).unwrap();
        assert_eq!(decoded.vanity_nonce, 300);

        // Trailing byte 0 for default vanity_nonce.
        expected.truncate(expected.len() - 2);
        expected.push(0);
        let zero = InstrumentContractTXN { vanity_nonce: 0, ..txn };
        assert_eq!(postcard::to_allocvec(&zero).unwrap(), expected);
    }

    #[test]
    fn coin_and_mint_match_validator_fixtures() {
        // Cross-checked against postcard_bounds_test.cpp::coin_fixture & mint_fixture.
        let coin = CoinTXN { contract_id: "K".to_string(), ..Default::default() };
        assert_eq!(
            base64::decode(&serialize(&coin)).unwrap(),
            vec![1, b'K', 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        let mint = MintTXN {
            contract_id: "K".to_string(),
            amount: "7".to_string(),
            recipient_address: "wallet".to_string(),
        };
        assert_eq!(
            base64::decode(&serialize(&mint)).unwrap(),
            vec![1, b'K', 1, b'7', 6, b'w', b'a', b'l', b'l', b'e', b't']
        );
    }

    #[test]
    fn mint_payload_remains_unprefixed() {
        let txn = MintTXN {
            contract_id: "X".to_string(), amount: "1".to_string(),
            recipient_address: "Y".to_string(),
        };
        assert_eq!(base64::decode(&serialize(&txn)).unwrap(),
                   vec![1, b'X', 1, b'1', 1, b'Y']);
    }

    #[test]
    fn emit_cross_language_wire_vectors() {
        let grant = RestrictedKey {
            public_key: PublicKey::Wallet("Key".to_string()),
            update_contract: true, transfer: true, mint: true, vote: true,
            propose: true, compliance: true, expense_ratio: true, revoke: true,
            key_weight: 5, ..Default::default()
        };
        let contract = InstrumentContractTXN {
            contract_version: 1, symbol: "S".to_string(), name: "N".to_string(),
            ..Default::default()
        };
        let update = ContractUpdateTXN {
            contract_id: "X".to_string(), contract_version: 1, ..Default::default()
        };
        let mut contract_grants = contract.clone();
        contract_grants.restricted_keys.push(grant.clone());
        let mut update_grants = update.clone();
        update_grants.restricted_keys.push(grant);
        let mint = MintTXN {
            contract_id: "X".to_string(), amount: "1".to_string(),
            recipient_address: "Y".to_string(),
        };
        let coin = CoinTXN { contract_id: "X".to_string(), ..Default::default() };
        for (name, payload) in [
            ("contract_default", serialize_native(&contract, CONTRACT_V2_PREFIX)),
            ("contract_grants", serialize_native(&contract_grants, CONTRACT_V2_PREFIX)),
            ("contract_update_default", serialize_native(&update, CONTRACT_UPDATE_V2_PREFIX)),
            ("contract_update_grants", serialize_native(&update_grants, CONTRACT_UPDATE_V2_PREFIX)),
            ("mint_control", serialize(&mint)),
            ("coin_control", serialize(&coin)),
        ] {
            println!("SDK_GOLDEN {} {}", name, payload);
        }
        for number in [17u8, 18] {
            let bytes = [number, 0, 1]; // type, empty payload, Current sender
            assert!(postcard::from_bytes::<NetworkTXN>(&bytes).is_err());
            println!("SDK_GOLDEN retired_{}_network {}", number, base64::encode(&bytes));
        }
        // Coin and mint helpers retain their exact unprefixed wire bytes.
        assert_eq!(base64::decode(&serialize(&coin)).unwrap(),
                   vec![1, b'X', 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(base64::decode(&serialize(&mint)).unwrap(),
                   vec![1, b'X', 1, b'1', 1, b'Y']);
    }
}
