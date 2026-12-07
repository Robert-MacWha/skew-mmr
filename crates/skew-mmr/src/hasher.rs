#[cfg(test)]
use std::collections::hash_map::DefaultHasher;
#[cfg(test)]
use std::hash::{Hash as _, Hasher as _};

#[cfg(feature = "keccak")]
use sha3::{Digest as _, Keccak256};

/// Hasher trait for hashing an element in a `SkewMmr`.
pub trait Hasher<E> {
    /// A collision-resistant hash function that hashes three elements.
    fn hash(element: &E, left: &E, right: &E) -> E;
}

/// Hashes 32-byte words as `keccak256(abi.encode(element, left, right))`, the default `_hash`
/// of `SkewMmrWithHistory.sol`.
#[cfg(feature = "keccak")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeccakHasher;

#[cfg(feature = "keccak")]
impl Hasher<[u8; 32]> for KeccakHasher {
    fn hash(element: &[u8; 32], left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
        Keccak256::new()
            .chain_update(element)
            .chain_update(left)
            .chain_update(right)
            .finalize()
            .into()
    }
}

/// Mock hasher impl for testing.
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MockHasher;

#[cfg(test)]
impl Hasher<u64> for MockHasher {
    fn hash(element: &u64, left: &u64, right: &u64) -> u64 {
        let mut state = DefaultHasher::new();
        element.hash(&mut state);
        left.hash(&mut state);
        right.hash(&mut state);
        state.finish()
    }
}

#[cfg(all(test, feature = "keccak"))]
mod tests {
    use std::array::from_fn;

    use super::*;

    /// `keccak256(abi.encode(element, left, right))`, as `cast keccak` computes it. The
    /// TypeScript `keccakHasher` pins the same vectors.
    #[test]
    fn keccak_matches_the_contracts_default_hash() {
        let zero = "0000000000000000000000000000000000000000000000000000000000000000";
        let one = "0000000000000000000000000000000000000000000000000000000000000001";
        let two = "0000000000000000000000000000000000000000000000000000000000000002";
        let three = "0000000000000000000000000000000000000000000000000000000000000003";
        let top = "8000000000000000000000000000000000000000000000000000000000000000";
        let max = "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff";
        let mixed = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

        assert_eq!(
            hash(zero, zero, zero),
            word("46700b4d40ac5c35af2c22dda2787a91eb567b06c924a8fb8ae9a05b20c08c21")
        );
        assert_eq!(
            hash(one, zero, zero),
            word("255ace0592d6d0057743ec81f2494d71fe5466986a2fd6f28c632dc1ef83d48b")
        );
        assert_eq!(
            hash(one, two, three),
            word("6e0c627900b24bd432fe7b1f713f1b0744091a646a9fe4a65a18dfed21f2949c")
        );
        assert_eq!(
            hash(top, max, mixed),
            word("803fc66c9572e7fc9f5405dbb49e336f9bb94c89cac1ebe7ff0f71b03b6e583b")
        );
    }

    fn hash(element: &str, left: &str, right: &str) -> [u8; 32] {
        KeccakHasher::hash(&word(element), &word(left), &word(right))
    }

    fn word(hex: &str) -> [u8; 32] {
        from_fn(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).expect("a hex byte"))
    }
}
