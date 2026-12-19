use crate::ffi;
use crate::query;
use crate::wallet;

/// Identifies which wallet the operation acts through.
#[derive(Debug, Clone)]
pub enum Sender {
    /// The wallet of whoever invoked the contract (the transaction signer).
    Caller,
    /// This smart contract's own wallet.
    Sc,
    /// The currently-executing contract in a delegatecall chain.
    Current,
    /// A different smart contract's wallet. `instance` defaults to `"1"` if `None`.
    Delegate {
        contract: String,
        instance: Option<String>,
    },
    /// A derived wallet owned by this smart contract, identified by its seed.
    Derived { seed: String },
    /// A derived wallet owned by the currently-executing contract in a
    /// delegatecall chain, identified by its seed.
    DerivedCurrent { seed: String },
    /// A derived wallet owned by a delegated smart contract. `instance` defaults to `"1"` if `None`.
    DerivedDelegate {
        seed: String,
        contract: String,
        instance: Option<String>,
    },
}

fn result_bool(f: impl FnOnce() -> i32) -> bool {
    let buf = crate::output::read_output(f);
    matches!(String::from_utf8(buf).as_deref(), Ok("OK"))
}

fn result_string(f: impl FnOnce() -> i32) -> String {
    let buf = crate::output::read_output(f);
    String::from_utf8(buf).unwrap()
}

/// Send `amount` of `token` to `to`.
pub fn send(token: &str, amount: &str, to: &str, sender: &Sender) -> bool {
    let t = token.as_ptr();
    let tl = token.len() as i32;
    let a = amount.as_ptr();
    let al = amount.len() as i32;
    let d = to.as_ptr();
    let dl = to.len() as i32;

    match sender {
        Sender::Caller => result_bool(|| unsafe { ffi::transfer(t, tl, a, al, d, dl) }),
        Sender::Sc => result_bool(|| unsafe { ffi::send(t, tl, a, al, d, dl) }),
        Sender::Current => result_bool(|| unsafe { ffi::current_send(t, tl, a, al, d, dl) }),
        Sender::Delegate { contract, instance } => {
            let w = query::contract_wallet(contract, instance.as_deref());
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            result_bool(|| unsafe { ffi::delegate_send(t, tl, a, al, d, dl, wp, wl) })
        }
        Sender::Derived { seed } => {
            let w = wallet::derive(seed);
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            result_bool(|| unsafe { ffi::derived_send(t, tl, a, al, d, dl, wp, wl) })
        }
        Sender::DerivedCurrent { seed } => {
            let w = wallet::derive_current(seed);
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            result_bool(|| unsafe { ffi::derived_current_send(t, tl, a, al, d, dl, wp, wl) })
        }
        Sender::DerivedDelegate {
            seed,
            contract,
            instance,
        } => {
            let w = wallet::derive_delegate(seed, contract, instance.as_deref());
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            let c = contract.as_ptr();
            let cl = contract.len() as i32;
            let inst = instance.as_deref().unwrap_or("1");
            let ip = inst.as_ptr();
            let il = inst.len() as i32;
            result_bool(|| unsafe {
                ffi::derived_delegate_send(t, tl, a, al, d, dl, wp, wl, c, cl, ip, il)
            })
        }
    }
}

/// Send `amount` of `token` to `to` with an explicit contract-fee cap.
///
/// `fee_asset` is the expected fee asset contract ID and `max_fee` is the
/// maximum contract fee in that asset's raw units (`uint256` decimal string).
/// If the quoted contract fee uses a different asset or exceeds `max_fee`, the
/// host rejects the child transfer with `FAILED: Contract fee not authorized`
/// (returning `false`). Invalid `fee_asset` or non-`uint256` `max_fee` values
/// trap execution.
///
/// Note: `Sender::Caller` has no `*_with_fee_limit` host import and delegates
/// to `ffi::transfer`; caller-owned transfers remain governed by the caller's
/// signed per-execution allowance checks.
pub fn send_with_fee_limit(
    token: &str,
    amount: &str,
    to: &str,
    sender: &Sender,
    fee_asset: &str,
    max_fee: &str,
) -> bool {
    let t = token.as_ptr();
    let tl = token.len() as i32;
    let a = amount.as_ptr();
    let al = amount.len() as i32;
    let d = to.as_ptr();
    let dl = to.len() as i32;
    let fa = fee_asset.as_ptr();
    let fal = fee_asset.len() as i32;
    let mf = max_fee.as_ptr();
    let mfl = max_fee.len() as i32;

    match sender {
        Sender::Caller => result_bool(|| unsafe { ffi::transfer(t, tl, a, al, d, dl) }),
        Sender::Sc => {
            result_bool(|| unsafe { ffi::send_with_fee_limit(t, tl, a, al, d, dl, fa, fal, mf, mfl) })
        }
        Sender::Current => result_bool(|| unsafe {
            ffi::current_send_with_fee_limit(t, tl, a, al, d, dl, fa, fal, mf, mfl)
        }),
        Sender::Delegate { contract, instance } => {
            let w = query::contract_wallet(contract, instance.as_deref());
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            result_bool(|| unsafe {
                ffi::delegate_send_with_fee_limit(t, tl, a, al, d, dl, wp, wl, fa, fal, mf, mfl)
            })
        }
        Sender::Derived { seed } => {
            let w = wallet::derive(seed);
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            result_bool(|| unsafe {
                ffi::derived_send_with_fee_limit(t, tl, a, al, d, dl, wp, wl, fa, fal, mf, mfl)
            })
        }
        Sender::DerivedCurrent { seed } => {
            let w = wallet::derive_current(seed);
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            result_bool(|| unsafe {
                ffi::derived_current_send_with_fee_limit(
                    t, tl, a, al, d, dl, wp, wl, fa, fal, mf, mfl,
                )
            })
        }
        Sender::DerivedDelegate {
            seed,
            contract,
            instance,
        } => {
            let w = wallet::derive_delegate(seed, contract, instance.as_deref());
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            let c = contract.as_ptr();
            let cl = contract.len() as i32;
            let inst = instance.as_deref().unwrap_or("1");
            let ip = inst.as_ptr();
            let il = inst.len() as i32;
            result_bool(|| unsafe {
                ffi::derived_delegate_send_with_fee_limit(
                    t, tl, a, al, d, dl, wp, wl, c, cl, ip, il, fa, fal, mf, mfl,
                )
            })
        }
    }
}

/// Send `token` to multiple recipients in one operation.
/// `amounts` and `to` must be the same length.
/// `input_amount` is the total debited from the sender.
pub fn send_multi(
    token: &str,
    input_amount: &str,
    amounts: &[String],
    to: &[String],
    sender: &Sender,
) -> bool {
    let t = token.as_ptr();
    let tl = token.len() as i32;
    let ia = input_amount.as_ptr();
    let ial = input_amount.len() as i32;
    let amounts_joined = amounts.join(",");
    let aj = amounts_joined.as_ptr();
    let ajl = amounts_joined.len() as i32;
    let addrs_joined = to.join(",");
    let dj = addrs_joined.as_ptr();
    let djl = addrs_joined.len() as i32;

    match sender {
        Sender::Caller => {
            result_bool(|| unsafe { ffi::transfer_multi(t, tl, ia, ial, aj, ajl, dj, djl) })
        }
        Sender::Sc => result_bool(|| unsafe { ffi::send_multi(t, tl, ia, ial, aj, ajl, dj, djl) }),
        Sender::Current => {
            result_bool(|| unsafe { ffi::current_send_multi(t, tl, ia, ial, aj, ajl, dj, djl) })
        }
        Sender::Delegate { contract, instance } => {
            let w = query::contract_wallet(contract, instance.as_deref());
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            result_bool(|| unsafe {
                ffi::delegate_send_multi(t, tl, ia, ial, aj, ajl, dj, djl, wp, wl)
            })
        }
        Sender::Derived { seed } => {
            let w = wallet::derive(seed);
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            result_bool(|| unsafe {
                ffi::derived_send_multi(t, tl, ia, ial, aj, ajl, dj, djl, wp, wl)
            })
        }
        Sender::DerivedCurrent { seed } => {
            let w = wallet::derive_current(seed);
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            result_bool(|| unsafe {
                ffi::derived_current_send_multi(t, tl, ia, ial, aj, ajl, dj, djl, wp, wl)
            })
        }
        Sender::DerivedDelegate {
            seed,
            contract,
            instance,
        } => {
            let w = wallet::derive_delegate(seed, contract, instance.as_deref());
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            let c = contract.as_ptr();
            let cl = contract.len() as i32;
            let inst = instance.as_deref().unwrap_or("1");
            let ip = inst.as_ptr();
            let il = inst.len() as i32;
            result_bool(|| unsafe {
                ffi::derived_delegate_send_multi(
                    t, tl, ia, ial, aj, ajl, dj, djl, wp, wl, c, cl, ip, il,
                )
            })
        }
    }
}

/// Send `token` to multiple recipients in one operation with an explicit contract-fee cap.
///
/// `amounts` and `to` must be the same length, and `input_amount` is the total
/// debited from the sender. `fee_asset` is the expected fee asset contract ID
/// and `max_fee` is the maximum contract fee in that asset's raw units
/// (`uint256` decimal string). If the quoted contract fee uses a different
/// asset or exceeds `max_fee`, the host rejects the transfer with
/// `FAILED: Contract fee not authorized` (returning `false`). Invalid
/// `fee_asset` or non-`uint256` `max_fee` values trap execution.
///
/// Note: `Sender::Caller` has no `*_with_fee_limit` host import and delegates
/// to `ffi::transfer_multi`; caller-owned transfers remain governed by the
/// caller's signed per-execution allowance checks.
pub fn send_multi_with_fee_limit(
    token: &str,
    input_amount: &str,
    amounts: &[String],
    to: &[String],
    sender: &Sender,
    fee_asset: &str,
    max_fee: &str,
) -> bool {
    let t = token.as_ptr();
    let tl = token.len() as i32;
    let ia = input_amount.as_ptr();
    let ial = input_amount.len() as i32;
    let amounts_joined = amounts.join(",");
    let aj = amounts_joined.as_ptr();
    let ajl = amounts_joined.len() as i32;
    let addrs_joined = to.join(",");
    let dj = addrs_joined.as_ptr();
    let djl = addrs_joined.len() as i32;
    let fa = fee_asset.as_ptr();
    let fal = fee_asset.len() as i32;
    let mf = max_fee.as_ptr();
    let mfl = max_fee.len() as i32;

    match sender {
        Sender::Caller => {
            result_bool(|| unsafe { ffi::transfer_multi(t, tl, ia, ial, aj, ajl, dj, djl) })
        }
        Sender::Sc => result_bool(|| unsafe {
            ffi::send_multi_with_fee_limit(t, tl, ia, ial, aj, ajl, dj, djl, fa, fal, mf, mfl)
        }),
        Sender::Current => result_bool(|| unsafe {
            ffi::current_send_multi_with_fee_limit(
                t, tl, ia, ial, aj, ajl, dj, djl, fa, fal, mf, mfl,
            )
        }),
        Sender::Delegate { contract, instance } => {
            let w = query::contract_wallet(contract, instance.as_deref());
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            result_bool(|| unsafe {
                ffi::delegate_send_multi_with_fee_limit(
                    t, tl, ia, ial, aj, ajl, dj, djl, wp, wl, fa, fal, mf, mfl,
                )
            })
        }
        Sender::Derived { seed } => {
            let w = wallet::derive(seed);
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            result_bool(|| unsafe {
                ffi::derived_send_multi_with_fee_limit(
                    t, tl, ia, ial, aj, ajl, dj, djl, wp, wl, fa, fal, mf, mfl,
                )
            })
        }
        Sender::DerivedCurrent { seed } => {
            let w = wallet::derive_current(seed);
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            result_bool(|| unsafe {
                ffi::derived_current_send_multi_with_fee_limit(
                    t, tl, ia, ial, aj, ajl, dj, djl, wp, wl, fa, fal, mf, mfl,
                )
            })
        }
        Sender::DerivedDelegate {
            seed,
            contract,
            instance,
        } => {
            let w = wallet::derive_delegate(seed, contract, instance.as_deref());
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            let c = contract.as_ptr();
            let cl = contract.len() as i32;
            let inst = instance.as_deref().unwrap_or("1");
            let ip = inst.as_ptr();
            let il = inst.len() as i32;
            result_bool(|| unsafe {
                ffi::derived_delegate_send_multi_with_fee_limit(
                    t, tl, ia, ial, aj, ajl, dj, djl, wp, wl, c, cl, ip, il, fa, fal, mf, mfl,
                )
            })
        }
    }
}

/// Send the entire balance of all tokens to `to`.
pub fn send_all(to: &str, sender: &Sender) -> String {
    let d = to.as_ptr();
    let dl = to.len() as i32;

    match sender {
        Sender::Caller => result_string(|| unsafe { ffi::transfer_all(d, dl) }),
        Sender::Sc => result_string(|| unsafe { ffi::send_all(d, dl) }),
        Sender::Current => result_string(|| unsafe { ffi::current_send_all(d, dl) }),
        Sender::Delegate { contract, instance } => {
            let w = query::contract_wallet(contract, instance.as_deref());
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            result_string(|| unsafe { ffi::delegate_send_all(d, dl, wp, wl) })
        }
        Sender::Derived { seed } => {
            let w = wallet::derive(seed);
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            result_string(|| unsafe { ffi::derived_send_all(d, dl, wp, wl) })
        }
        Sender::DerivedCurrent { seed } => {
            let w = wallet::derive_current(seed);
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            result_string(|| unsafe { ffi::derived_current_send_all(d, dl, wp, wl) })
        }
        Sender::DerivedDelegate {
            seed,
            contract,
            instance,
        } => {
            let w = wallet::derive_delegate(seed, contract, instance.as_deref());
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            let c = contract.as_ptr();
            let cl = contract.len() as i32;
            let inst = instance.as_deref().unwrap_or("1");
            let ip = inst.as_ptr();
            let il = inst.len() as i32;
            result_string(|| unsafe {
                ffi::derived_delegate_send_all(d, dl, wp, wl, c, cl, ip, il)
            })
        }
    }
}

/// Send the entire balance of all tokens to `to` with an explicit contract-fee cap.
///
/// `fee_asset` is the expected fee asset contract ID and `max_fee` is the
/// cumulative maximum contract fee in that asset's raw units (`uint256` decimal
/// string) across all attempted child transfers in this sweep. If any child
/// quotes a different fee asset or would exceed the remaining fee budget, the
/// host rejects that child with `FAILED: Contract fee not authorized`. Invalid
/// `fee_asset` or non-`uint256` `max_fee` values trap execution.
///
/// Note: `Sender::Caller` has no `*_with_fee_limit` host import and delegates
/// to `ffi::transfer_all`; caller-owned transfers remain governed by the
/// caller's signed per-execution allowance checks.
pub fn send_all_with_fee_limit(
    to: &str,
    sender: &Sender,
    fee_asset: &str,
    max_fee: &str,
) -> String {
    let d = to.as_ptr();
    let dl = to.len() as i32;
    let fa = fee_asset.as_ptr();
    let fal = fee_asset.len() as i32;
    let mf = max_fee.as_ptr();
    let mfl = max_fee.len() as i32;

    match sender {
        Sender::Caller => result_string(|| unsafe { ffi::transfer_all(d, dl) }),
        Sender::Sc => {
            result_string(|| unsafe { ffi::send_all_with_fee_limit(d, dl, fa, fal, mf, mfl) })
        }
        Sender::Current => result_string(|| unsafe {
            ffi::current_send_all_with_fee_limit(d, dl, fa, fal, mf, mfl)
        }),
        Sender::Delegate { contract, instance } => {
            let w = query::contract_wallet(contract, instance.as_deref());
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            result_string(|| unsafe {
                ffi::delegate_send_all_with_fee_limit(d, dl, wp, wl, fa, fal, mf, mfl)
            })
        }
        Sender::Derived { seed } => {
            let w = wallet::derive(seed);
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            result_string(|| unsafe {
                ffi::derived_send_all_with_fee_limit(d, dl, wp, wl, fa, fal, mf, mfl)
            })
        }
        Sender::DerivedCurrent { seed } => {
            let w = wallet::derive_current(seed);
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            result_string(|| unsafe {
                ffi::derived_current_send_all_with_fee_limit(d, dl, wp, wl, fa, fal, mf, mfl)
            })
        }
        Sender::DerivedDelegate {
            seed,
            contract,
            instance,
        } => {
            let w = wallet::derive_delegate(seed, contract, instance.as_deref());
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            let c = contract.as_ptr();
            let cl = contract.len() as i32;
            let inst = instance.as_deref().unwrap_or("1");
            let ip = inst.as_ptr();
            let il = inst.len() as i32;
            result_string(|| unsafe {
                ffi::derived_delegate_send_all_with_fee_limit(
                    d, dl, wp, wl, c, cl, ip, il, fa, fal, mf, mfl,
                )
            })
        }
    }
}

/// Deposit the caller's `amount` of `token` into a contract wallet.
///
/// `Sender::Caller` is not supported and returns `false`.
pub fn deposit(token: &str, amount: &str, into: &Sender) -> bool {
    let t = token.as_ptr();
    let tl = token.len() as i32;
    let a = amount.as_ptr();
    let al = amount.len() as i32;

    match into {
        Sender::Caller => false,
        Sender::Sc => result_bool(|| unsafe { ffi::hold(t, tl, a, al) }),
        Sender::Current => result_bool(|| unsafe { ffi::current_hold(t, tl, a, al) }),
        Sender::Delegate { contract, instance } => {
            let w = query::contract_wallet(contract, instance.as_deref());
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            result_bool(|| unsafe { ffi::delegate_hold(t, tl, a, al, wp, wl) })
        }
        Sender::Derived { seed } => {
            let w = wallet::derive(seed);
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            result_bool(|| unsafe { ffi::derived_hold(t, tl, a, al, wp, wl) })
        }
        Sender::DerivedCurrent { seed } => {
            let w = wallet::derive_current(seed);
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            result_bool(|| unsafe { ffi::derived_current_hold(t, tl, a, al, wp, wl) })
        }
        Sender::DerivedDelegate {
            seed,
            contract,
            instance,
        } => {
            let w = wallet::derive_delegate(seed, contract, instance.as_deref());
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            let c = contract.as_ptr();
            let cl = contract.len() as i32;
            let inst = instance.as_deref().unwrap_or("1");
            let ip = inst.as_ptr();
            let il = inst.len() as i32;
            result_bool(|| unsafe {
                ffi::derived_delegate_hold(t, tl, a, al, wp, wl, c, cl, ip, il)
            })
        }
    }
}

/// Burn `amount` of `token` from the sender's wallet.
pub fn burn(token: &str, amount: &str, sender: &Sender) -> bool {
    send(token, amount, ":fire:", sender)
}

/// Burn `amount` of `token` from the sender's wallet with an explicit contract-fee cap.
///
/// Delegates to [`send_with_fee_limit`] with recipient `":fire:"`. See
/// [`send_with_fee_limit`] for fee-limit and `Sender::Caller` semantics.
pub fn burn_with_fee_limit(
    token: &str,
    amount: &str,
    sender: &Sender,
    fee_asset: &str,
    max_fee: &str,
) -> bool {
    send_with_fee_limit(token, amount, ":fire:", sender, fee_asset, max_fee)
}

/// Mint `amount` of `token` to `to`.
///
/// Only supports `Sender::Sc`, `Current`, and `Delegate`.
/// `Caller`, `Derived`, `DerivedCurrent`, and `DerivedDelegate` return `false`.
pub fn mint(token: &str, amount: &str, to: &str, sender: &Sender) -> bool {
    let t = token.as_ptr();
    let tl = token.len() as i32;
    let a = amount.as_ptr();
    let al = amount.len() as i32;
    let d = to.as_ptr();
    let dl = to.len() as i32;

    match sender {
        Sender::Sc => result_bool(|| unsafe { ffi::mint(t, tl, a, al, d, dl) }),
        Sender::Current => result_bool(|| unsafe { ffi::current_mint(t, tl, a, al, d, dl) }),
        Sender::Delegate { contract, instance } => {
            let w = query::contract_wallet(contract, instance.as_deref());
            let wp = w.as_ptr();
            let wl = w.len() as i32;
            result_bool(|| unsafe { ffi::delegate_mint(t, tl, a, al, d, dl, wp, wl) })
        }
        _ => false,
    }
}
