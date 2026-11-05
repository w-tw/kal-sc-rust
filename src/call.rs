use crate::ffi;

fn ffi_call(
    contract: &str,
    instance: &str,
    function: &str,
    params: &[String],
    call: unsafe extern "C" fn(
        *const u8,
        i32,
        *const u8,
        i32,
        *const u8,
        i32,
        *const u8,
        i32,
    ) -> i32,
) -> Vec<String> {
    let encoded = crate::call_codec::encode_params(params);
    let buffer = crate::output::read_output(|| unsafe {
        call(
            contract.as_ptr(),
            contract.len() as i32,
            instance.as_ptr(),
            instance.len() as i32,
            function.as_ptr(),
            function.len() as i32,
            encoded.as_ptr(),
            encoded.len() as i32,
        )
    });
    crate::call_codec::decode_results(&buffer)
}

/// Call a function on another smart contract.
/// Executes in the context of the *target* contract (its own state and wallet).
/// Returns the result strings emitted by the target function.
pub fn execute(contract: &str, instance: &str, function: &str, params: &[String]) -> Vec<String> {
    ffi_call(contract, instance, function, params, ffi::call)
}

/// Delegatecall a function on another smart contract.
/// Executes in the context of the *calling* contract (this contract's state and wallet).
/// Returns the result strings emitted by the target function.
pub fn delegate(contract: &str, instance: &str, function: &str, params: &[String]) -> Vec<String> {
    ffi_call(contract, instance, function, params, ffi::delegatecall)
}
