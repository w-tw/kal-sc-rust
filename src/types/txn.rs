use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum TxnSender {
    Delegate {
        sc_name: String,
        sc_instance: String,
    },
    Current,
    ContractBefore,
    OriginalContract,
    User,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct NetworkTXN {
    pub(crate) txn_type: TransactionType,
    pub(crate) payload: String,
    pub(crate) sender: TxnSender,
}

// Numeric wire values are protocol identifiers. Retired values stay invalid;
// deriving ordinary enum serialization after removing variants would renumber
// all later Postcard transactions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u32)]
pub enum TransactionType {
    #[default]
    UnknownType = 0,
    CoinType = 1,
    MintType = 2,
    ItemMintType = 3,
    ContractTxnType = 4,
    VoteType = 5,
    ProposalType = 6,
    SmartContractType = 7,
    SmartContractExecuteType = 8,
    ExpenseRatioType = 9,
    NftType = 10,
    UpdateContractType = 11,
    ValidatorRegistrationType = 12,
    ValidatorHeartbeatType = 13,
    ProposalResultType = 14,
    DelegatedVotingType = 15,
    RevokeType = 16,
    ComplianceType = 19,
    SbtBurnType = 20,
    RequiredVersion = 21,
    SmartContractInstantiateType = 22,
    AllowanceType = 23,
    ProposalCancelType = 24,
}

// Keep Serde's named unit variants for human-readable formats. Empty slots are
// retired wire values and are never accepted by deserialization.
const TRANSACTION_TYPE_NAMES: &[&str] = &[
    "UnknownType", "CoinType", "MintType", "ItemMintType", "ContractTxnType",
    "VoteType", "ProposalType", "SmartContractType", "SmartContractExecuteType",
    "ExpenseRatioType", "NftType", "UpdateContractType", "ValidatorRegistrationType",
    "ValidatorHeartbeatType", "ProposalResultType", "DelegatedVotingType", "RevokeType",
    "", "", "ComplianceType", "SbtBurnType", "RequiredVersion",
    "SmartContractInstantiateType", "AllowanceType", "ProposalCancelType",
];

impl Serialize for TransactionType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_unit_variant("TransactionType", *self as u32,
                                          TRANSACTION_TYPE_NAMES[*self as usize])
    }
}

impl<'de> Deserialize<'de> for TransactionType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if !deserializer.is_human_readable() {
            return Self::try_from(u32::deserialize(deserializer)?).map_err(serde::de::Error::custom);
        }

        struct Variant(TransactionType);
        struct VariantVisitor;
        impl<'de> serde::de::Visitor<'de> for VariantVisitor {
            type Value = Variant;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a live transaction variant")
            }

            fn visit_u64<E: serde::de::Error>(self, value: u64) -> Result<Variant, E> {
                let number = u32::try_from(value).map_err(E::custom)?;
                TransactionType::try_from(number).map(Variant).map_err(E::custom)
            }

            fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Variant, E> {
                if !value.is_empty() {
                    if let Some(number) = TRANSACTION_TYPE_NAMES.iter().position(|name| *name == value) {
                        return TransactionType::try_from(number as u32).map(Variant).map_err(E::custom);
                    }
                }
                Err(E::custom("unknown or retired transaction type"))
            }
        }
        impl<'de> Deserialize<'de> for Variant {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                deserializer.deserialize_identifier(VariantVisitor)
            }
        }
        struct TypeVisitor;
        impl<'de> serde::de::Visitor<'de> for TypeVisitor {
            type Value = TransactionType;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a live transaction variant")
            }

            fn visit_enum<A: serde::de::EnumAccess<'de>>(self, value: A) -> Result<TransactionType, A::Error> {
                let (variant, access) = value.variant::<Variant>()?;
                serde::de::VariantAccess::unit_variant(access)?;
                Ok(variant.0)
            }
        }
        deserializer.deserialize_enum("TransactionType", TRANSACTION_TYPE_NAMES, TypeVisitor)
    }
}

impl From<TransactionType> for u32 {
    fn from(value: TransactionType) -> Self {
        value as u32
    }
}

impl TryFrom<u32> for TransactionType {
    type Error = &'static str;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::UnknownType),
            1 => Ok(Self::CoinType),
            2 => Ok(Self::MintType),
            3 => Ok(Self::ItemMintType),
            4 => Ok(Self::ContractTxnType),
            5 => Ok(Self::VoteType),
            6 => Ok(Self::ProposalType),
            7 => Ok(Self::SmartContractType),
            8 => Ok(Self::SmartContractExecuteType),
            9 => Ok(Self::ExpenseRatioType),
            10 => Ok(Self::NftType),
            11 => Ok(Self::UpdateContractType),
            12 => Ok(Self::ValidatorRegistrationType),
            13 => Ok(Self::ValidatorHeartbeatType),
            14 => Ok(Self::ProposalResultType),
            15 => Ok(Self::DelegatedVotingType),
            16 => Ok(Self::RevokeType),
            19 => Ok(Self::ComplianceType),
            20 => Ok(Self::SbtBurnType),
            21 => Ok(Self::RequiredVersion),
            22 => Ok(Self::SmartContractInstantiateType),
            23 => Ok(Self::AllowanceType),
            24 => Ok(Self::ProposalCancelType),
            _ => Err("unknown or retired transaction type"),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct ContractUpdateTXN {
    pub contract_id: String,
    pub contract_version: u64,
    pub name: Option<String>,
    pub governance: Option<Governance>,
    pub restricted_keys: Vec<RestrictedKey>,
    pub contract_fees: Option<ContractFees>,
    pub custom_parameters: Vec<KeyValuePair>,
    pub expense_ratio: Vec<ExpenseRatio>,
    pub token_compliance: Vec<TokenCompliance>,
    pub kyc_status: Option<bool>,
    pub immutable_kyc_status: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct InstrumentContractTXN {
    pub contract_version: u64,
    pub symbol: String,
    pub name: String,
    pub governance: Option<Governance>,
    pub restricted_keys: Vec<RestrictedKey>,
    pub max_supply: Option<String>,
    pub contract_fees: Option<ContractFees>,
    pub premint_wallets: Vec<PreMintWallet>,
    pub coin_denomination: Option<CoinDenomination>,
    pub custom_parameters: Vec<KeyValuePair>,
    pub contract_id: String,
    pub expense_ratio: Vec<ExpenseRatio>,
    pub contract_type: ContractType,
    pub update_contract_fees: bool,
    pub update_expense_ratio: bool,
    pub token_compliance: Vec<TokenCompliance>,
    pub kyc_status: bool,
    pub immutable_kyc_status: bool,
    pub max_supply_release: Vec<MaxSupplyRelease>,
    /// Optional nonce used for vanity contract-ID derivation. Defaults to `0`.
    pub vanity_nonce: u64,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct PreMintWallet {
    pub address: String,
    pub amount: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CoinDenomination {
    pub denomination_name: String,
    pub amount: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct MaxSupplyRelease {
    pub release_date: ProtoTimestamp,
    pub amount: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ContractType {
    #[default]
    Token,
    Nft,
    Sbt,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct VotingInstrumentRatio {
    pub contract_id: String,
    pub numerator: u64,
    pub denominator: u64,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct Governance {
    pub governance_type: GovernanceType,
    pub regular_quorum: u32,
    /// Deprecated positional slot retained for Postcard wire compatibility.
    pub fast_quorum: Option<u32>,
    pub voting_instrument: Vec<String>,
    pub threshold: u32,
    pub chicken_dinner: Option<bool>,
    pub allow_multi: bool,
    pub voting_period: Option<u32>,
    pub allowed_proposal_instrument: Vec<String>,
    pub proposal_period: Option<ProposalPeriod>,
    pub stage_length: Vec<Stage>,
    pub start_timestamp: Option<ProtoTimestamp>,
    pub max_approved: Option<u32>,
    pub voting_ratio: Vec<VotingInstrumentRatio>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct Stage {
    pub length: u32,
    pub period: ProposalPeriod,
    pub break_stage: bool,
    pub max_approved: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct RestrictedKey {
    pub public_key: PublicKey,
    pub global: bool,
    pub update_contract: bool,
    pub transfer: bool,
    pub mint: bool,
    pub vote: bool,
    pub propose: bool,
    pub compliance: bool,
    pub expense_ratio: bool,
    pub revoke: bool,
    pub key_weight: u32,
}

/// Contract grant / authorization identity matching the validator's
/// `GrantIdentity`-tagged `PublicKey` Postcard layout.
///
/// On the wire (Postcard), discriminants are **1-based**:
/// - `1` = [`PublicKey::Wallet`] (Base58-encoded wallet address)
/// - `2` = [`PublicKey::Governance`] (e.g. `"gov_<contract_id>"`)
/// - `3` = [`PublicKey::SmartContract`] (e.g. `"sc_<contract>_<instance>"`)
/// - `4` = [`PublicKey::ParentContract`] (parent contract ID)
///
/// Discriminant `0` and values `>= 5` are rejected on deserialization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PublicKey {
    /// Base58-encoded wallet address (wire discriminant `1`).
    Wallet(String),
    /// Governance auth identifier, e.g. `"gov_<contract_id>"` (wire discriminant `2`).
    Governance(String),
    /// Smart-contract auth identifier, e.g. `"sc_<contract>_<instance>"` (wire discriminant `3`).
    SmartContract(String),
    /// Parent-contract identifier (wire discriminant `4`).
    ParentContract(String),
}

impl Default for PublicKey {
    fn default() -> Self {
        Self::Wallet(String::new())
    }
}

const PUBLIC_KEY_VARIANTS: &[&str] = &["Wallet", "Governance", "SmartContract", "ParentContract"];

impl Serialize for PublicKey {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Wallet(value) => {
                serializer.serialize_newtype_variant("PublicKey", 1, "Wallet", value)
            }
            Self::Governance(value) => {
                serializer.serialize_newtype_variant("PublicKey", 2, "Governance", value)
            }
            Self::SmartContract(value) => {
                serializer.serialize_newtype_variant("PublicKey", 3, "SmartContract", value)
            }
            Self::ParentContract(value) => {
                serializer.serialize_newtype_variant("PublicKey", 4, "ParentContract", value)
            }
        }
    }
}

impl<'de> Deserialize<'de> for PublicKey {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if !deserializer.is_human_readable() {
            struct BinaryPublicKeyVisitor;
            impl<'de> serde::de::Visitor<'de> for BinaryPublicKeyVisitor {
                type Value = PublicKey;

                fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                    formatter.write_str("a 1-based PublicKey discriminant (1..=4) followed by a string")
                }

                fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<PublicKey, A::Error> {
                    let tag: u32 = seq
                        .next_element()?
                        .ok_or_else(|| serde::de::Error::invalid_length(0, &self))?;
                    if !(1..=4).contains(&tag) {
                        return Err(serde::de::Error::custom(
                            "invalid PublicKey discriminant (expected 1..=4)",
                        ));
                    }
                    let value: String = seq
                        .next_element()?
                        .ok_or_else(|| serde::de::Error::invalid_length(1, &self))?;
                    Ok(match tag {
                        1 => PublicKey::Wallet(value),
                        2 => PublicKey::Governance(value),
                        3 => PublicKey::SmartContract(value),
                        4 => PublicKey::ParentContract(value),
                        _ => unreachable!(),
                    })
                }
            }
            return deserializer.deserialize_tuple(2, BinaryPublicKeyVisitor);
        }

        #[derive(Clone, Copy)]
        enum Variant {
            Wallet,
            Governance,
            SmartContract,
            ParentContract,
        }

        struct VariantVisitor;
        impl<'de> serde::de::Visitor<'de> for VariantVisitor {
            type Value = Variant;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a PublicKey variant (Wallet, Governance, SmartContract, or ParentContract)")
            }

            fn visit_u64<E: serde::de::Error>(self, value: u64) -> Result<Variant, E> {
                match value {
                    1 => Ok(Variant::Wallet),
                    2 => Ok(Variant::Governance),
                    3 => Ok(Variant::SmartContract),
                    4 => Ok(Variant::ParentContract),
                    _ => Err(E::custom("invalid PublicKey discriminant (expected 1..=4)")),
                }
            }

            fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Variant, E> {
                match value {
                    "Wallet" => Ok(Variant::Wallet),
                    "Governance" => Ok(Variant::Governance),
                    "SmartContract" => Ok(Variant::SmartContract),
                    "ParentContract" => Ok(Variant::ParentContract),
                    _ => Err(E::custom("unknown PublicKey variant")),
                }
            }
        }

        impl<'de> Deserialize<'de> for Variant {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                deserializer.deserialize_identifier(VariantVisitor)
            }
        }

        struct PublicKeyVisitor;
        impl<'de> serde::de::Visitor<'de> for PublicKeyVisitor {
            type Value = PublicKey;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a PublicKey enum")
            }

            fn visit_enum<A: serde::de::EnumAccess<'de>>(self, data: A) -> Result<PublicKey, A::Error> {
                let (variant, access) = data.variant::<Variant>()?;
                let value = serde::de::VariantAccess::newtype_variant::<String>(access)?;
                Ok(match variant {
                    Variant::Wallet => PublicKey::Wallet(value),
                    Variant::Governance => PublicKey::Governance(value),
                    Variant::SmartContract => PublicKey::SmartContract(value),
                    Variant::ParentContract => PublicKey::ParentContract(value),
                })
            }
        }

        deserializer.deserialize_enum("PublicKey", PUBLIC_KEY_VARIANTS, PublicKeyVisitor)
    }
}

impl PublicKey {
    /// Build a [`PublicKey::SmartContract`] authorizing a smart contract,
    /// identified by its `contract` name and optional `instance` (defaults to `"1"`).
    ///
    /// Uses the same `"sc_<contract>_<instance>"` format returned by
    /// [`crate::wallet::sc_auth`].
    pub fn sc(contract: &str, instance: Option<&str>) -> Self {
        let inst = instance.unwrap_or("1");
        PublicKey::SmartContract(format!("sc_{contract}_{inst}"))
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct ContractFees {
    pub fee: String,
    /// Base58-encoded fee recipient wallet address.
    pub fee_address: Option<String>,
    pub burn: String,
    pub validator: String,
    pub allowed_fee_instrument: Vec<String>,
    pub contract_fee_type: ContractFeeType,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct KeyValuePair {
    pub key: String,
    pub value: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct ExpenseRatio {
    pub day: u32,
    pub month: u32,
    pub percent: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct TokenCompliance {
    pub compliance: Vec<Compliance>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct Compliance {
    pub contract_id: String,
    pub compliance_level: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct ProtoTimestamp {
    pub seconds: i64,
    pub nanos: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ContractFeeType {
    #[default]
    None,
    Fixed,
    CurEquivalent,
    Percentage,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GovernanceType {
    #[default]
    Adaptive,
    Staged,
    Cycle,
    Staggered,
    Remove,
    Granular,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProposalPeriod {
    #[default]
    Days,
    Months,
}

/// Full coin-transfer transaction, mirroring the network's `CoinTXN` proto
/// (minus `base`, which the network fills in from the transaction context).
///
/// Use this when you need the full expressiveness of a coin transfer: multiple
/// inputs, multiple outputs, explicit fee routing, etc. For the common
/// "send X of Y to one recipient" case, prefer [`crate::transfer::send`] from
/// the `transfer` module, which handles all of this internally.
///
/// # Address / key fields
///
/// Every wallet address or identity string in this transaction — including
/// `output_transfers[i].wallet_address` and `auth.public_key[i]` wallet
/// variants — is passed as a base58 `String`. The network decodes it on its
/// side. Raw binary fields (signatures, hashes) stay as `Vec<u8>`.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CoinTXN {
    pub contract_id: String,
    /// Sender authorization. For smart-contract-originated transfers the
    /// network populates `public_key`, `signature`, and `nonce` from the
    /// `TxnSender` context — callers typically leave this at `Default`.
    pub auth: TransferAuthentication,
    pub input_transfers: Vec<InputTransfers>,
    pub output_transfers: Vec<OutputTransfers>,
    /// Contract used to pay this transfer's contract-level fee, if the
    /// token being transferred has one configured. Leave as `None` when
    /// transferring a token without contract fees.
    pub contract_fee_id: Option<String>,
    pub contract_fee_amount: Option<String>,
}

/// Sender authentication for a `CoinTXN`. Mirrors the network's
/// `TransferAuthentication` proto. Each position in `public_key`,
/// `signature`, and `nonce` refers to the same signer.
///
/// For SC-originated transfers the network populates every field here from
/// the `TxnSender` context; callers typically leave this at `Default`.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct TransferAuthentication {
    pub public_key: Vec<PublicKey>,
    pub signature: Vec<Vec<u8>>,
    pub nonce: Vec<u64>,
    /// Base58-encoded allowance wallet addresses.
    pub allowance_address: Vec<String>,
    pub allowance_nonce: Vec<u64>,
}

/// Describes which signer (by index into `TransferAuthentication.public_key`)
/// is sending, how much, and how fees are split. Mirrors `InputTransfers`.
///
/// `fee_percent` and `contract_fee_percent` use a fixed-point scale where
/// `100_000_000` = 100%.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct InputTransfers {
    pub index: u64,
    pub amount: String,
    pub fee_percent: u32,
    pub contract_fee_percent: Option<u32>,
}

/// A single coin-transfer output. Mirrors `OutputTransfers`.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct OutputTransfers {
    /// Base58-encoded recipient wallet address.
    pub wallet_address: String,
    pub amount: String,
    pub memo: Option<String>,
}

/// Full mint transaction, mirroring the network's `MintTXN` proto (minus
/// `base`, which the network fills in).
///
/// For the common "mint X to Y" case, prefer [`crate::transfer::mint`] from
/// the `transfer` module.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct MintTXN {
    pub contract_id: String,
    pub amount: String,
    /// Base58-encoded recipient wallet address.
    pub recipient_address: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_key_postcard_one_based_discriminants() {
        let cases = [
            (1u8, PublicKey::Wallet("WALLET".to_string()), "WALLET"),
            (2u8, PublicKey::Governance("gov_ID".to_string()), "gov_ID"),
            (3u8, PublicKey::SmartContract("sc_foo_1".to_string()), "sc_foo_1"),
            (4u8, PublicKey::ParentContract("PARENT".to_string()), "PARENT"),
        ];
        for (tag, key, value) in cases {
            let bytes = postcard::to_allocvec(&key).unwrap();
            let mut expected = vec![tag, value.len() as u8];
            expected.extend_from_slice(value.as_bytes());
            assert_eq!(bytes, expected);
            let decoded: PublicKey = postcard::from_bytes(&bytes).unwrap();
            assert_eq!(decoded, key);
        }

        // Helper matches SmartContract variant.
        assert_eq!(
            PublicKey::sc("demo", None),
            PublicKey::SmartContract("sc_demo_1".to_string())
        );
        assert_eq!(
            PublicKey::sc("demo", Some("2")),
            PublicKey::SmartContract("sc_demo_2".to_string())
        );

        // Reject out-of-range discriminants (0 and >= 5).
        assert!(postcard::from_bytes::<PublicKey>(&[0, 1, b'X']).is_err());
        assert!(postcard::from_bytes::<PublicKey>(&[5, 1, b'X']).is_err());
        assert!(postcard::from_bytes::<PublicKey>(&[0]).is_err());
    }

    #[test]
    fn governance_granular_and_voting_ratio_round_trip() {
        assert_eq!(
            postcard::to_allocvec(&GovernanceType::Granular).unwrap(),
            vec![5]
        );
        let gov = Governance {
            governance_type: GovernanceType::Granular,
            regular_quorum: 10,
            fast_quorum: None,
            voting_instrument: vec!["KAL".to_string()],
            threshold: 51,
            chicken_dinner: Some(false),
            allow_multi: true,
            voting_period: Some(7),
            allowed_proposal_instrument: vec!["KAL".to_string()],
            proposal_period: Some(ProposalPeriod::Days),
            stage_length: vec![],
            start_timestamp: None,
            max_approved: None,
            voting_ratio: vec![VotingInstrumentRatio {
                contract_id: "TOK".to_string(),
                numerator: 1_000_000_000_000_000_000,
                denominator: 10,
            }],
        };
        let bytes = postcard::to_allocvec(&gov).unwrap();
        let decoded: Governance = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(decoded.governance_type, GovernanceType::Granular);
        assert_eq!(decoded.fast_quorum, None);
        assert_eq!(decoded.voting_ratio, gov.voting_ratio);
    }

    #[test]
    fn instrument_contract_includes_trailing_vanity_nonce() {
        let txn = InstrumentContractTXN {
            contract_version: 1,
            symbol: "S".to_string(),
            name: "N".to_string(),
            ..Default::default()
        };
        let bytes = postcard::to_allocvec(&txn).unwrap();
        assert_eq!(
            bytes,
            vec![
                1, 1, b'S', 1, b'N', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
            ]
        );

        let mut with_nonce = txn.clone();
        with_nonce.vanity_nonce = 42;
        let nonce_bytes = postcard::to_allocvec(&with_nonce).unwrap();
        assert_eq!(nonce_bytes.last().copied(), Some(42));
        let decoded: InstrumentContractTXN = postcard::from_bytes(&nonce_bytes).unwrap();
        assert_eq!(decoded.vanity_nonce, 42);
    }

    #[test]
    fn restricted_key_uses_one_based_public_key_default() {
        let key = RestrictedKey {
            update_contract: true,
            transfer: true,
            mint: true,
            vote: true,
            propose: true,
            compliance: true,
            expense_ratio: true,
            revoke: true,
            key_weight: 5,
            ..Default::default()
        };
        // PublicKey::Wallet("") => [1, 0], retained inert global slot [0],
        // eight grant bools, key_weight 5.
        assert_eq!(
            postcard::to_allocvec(&key).unwrap(),
            vec![1, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 5]
        );
    }
}
