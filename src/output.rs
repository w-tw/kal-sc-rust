//! Receive one owned host result without guessing a buffer size or replaying
//! the operation that produced it. The validator keeps the bytes pending until
//! `output_copy` consumes them into the allocation owned by this SDK call.

const MAX_OUTPUT_BYTES: usize = 16 * 1024 * 1024;

pub(crate) fn read_output(action: impl FnOnce() -> i32) -> Vec<u8> {
    read_output_with(action, |buffer| unsafe {
        // The checked result bound is below i32::MAX. Only initialized bytes
        // belonging to this allocation are exposed for the host to overwrite.
        crate::ffi::output_copy(buffer.as_mut_ptr(), buffer.len() as i32)
    })
}

fn read_output_with(action: impl FnOnce() -> i32, copy: impl FnOnce(&mut [u8]) -> i32) -> Vec<u8> {
    let length = usize::try_from(action()).expect("kal-sc: negative host output length");
    assert!(
        length <= MAX_OUTPUT_BYTES,
        "kal-sc: host output exceeds 16 MiB"
    );
    let mut buffer = vec![0u8; length];
    let copied = copy(&mut buffer);
    assert_eq!(copied, length as i32, "kal-sc: host output length changed");
    buffer
}

#[cfg(test)]
mod tests {
    use super::{read_output_with, MAX_OUTPUT_BYTES};
    use std::cell::Cell;
    use std::panic::{catch_unwind, AssertUnwindSafe};

    #[test]
    fn executes_once_and_copies_into_exact_initialized_length() {
        let executions = Cell::new(0);
        let result = read_output_with(
            || {
                executions.set(executions.get() + 1);
                5
            },
            |buffer| {
                assert_eq!(buffer, &[0; 5]);
                buffer.copy_from_slice(b"a\0bcd");
                5
            },
        );
        assert_eq!(executions.get(), 1);
        assert_eq!(result, b"a\0bcd");
    }

    #[test]
    fn consumes_empty_output_without_repeating_action() {
        let copies = Cell::new(0);
        let result = read_output_with(
            || 0,
            |buffer| {
                copies.set(copies.get() + 1);
                assert!(buffer.is_empty());
                0
            },
        );
        assert!(result.is_empty());
        assert_eq!(copies.get(), 1);
    }

    #[test]
    fn rejects_invalid_lengths_before_allocating_or_copying() {
        for length in [-1, i32::MIN, MAX_OUTPUT_BYTES as i32 + 1, i32::MAX] {
            let executions = Cell::new(0);
            let copies = Cell::new(0);
            let failed = catch_unwind(AssertUnwindSafe(|| {
                read_output_with(
                    || {
                        executions.set(executions.get() + 1);
                        length
                    },
                    |_| {
                        copies.set(copies.get() + 1);
                        length
                    },
                )
            }));
            assert!(failed.is_err());
            assert_eq!(executions.get(), 1);
            assert_eq!(copies.get(), 0);
        }
    }

    #[test]
    fn rejects_copy_length_mismatches_without_replaying_effects() {
        for copied in [-1, 0, 2, i32::MAX] {
            let executions = Cell::new(0);
            let failed = catch_unwind(AssertUnwindSafe(|| {
                read_output_with(
                    || {
                        executions.set(executions.get() + 1);
                        1
                    },
                    |buffer| {
                        assert_eq!(buffer.len(), 1);
                        copied
                    },
                )
            }));
            assert!(failed.is_err());
            assert_eq!(executions.get(), 1);
        }
    }

    #[test]
    fn saved_outputs_keep_independent_owned_allocations() {
        let first = read_output_with(
            || 3,
            |buffer| {
                buffer.copy_from_slice(b"one");
                3
            },
        );
        let mut second = read_output_with(
            || 3,
            |buffer| {
                buffer.copy_from_slice(b"two");
                3
            },
        );
        assert_ne!(first.as_ptr(), second.as_ptr());
        second.fill(b'!');
        drop(second);
        assert_eq!(first, b"one");
    }

    #[test]
    fn accepts_exact_result_limit() {
        let result = read_output_with(
            || MAX_OUTPUT_BYTES as i32,
            |buffer| {
                assert_eq!(buffer.len(), MAX_OUTPUT_BYTES);
                buffer[0] = 1;
                buffer[MAX_OUTPUT_BYTES - 1] = 2;
                MAX_OUTPUT_BYTES as i32
            },
        );
        assert_eq!(result[0], 1);
        assert_eq!(result[MAX_OUTPUT_BYTES - 1], 2);
    }
}
