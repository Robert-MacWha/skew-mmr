#[cfg(verus_only)]
mod spec;

#[cfg(verus_only)]
pub use spec::*;

pub trait Hasher: Sized {
    type In;
    type Out;

    fn hash(i: &Self::In) -> Self::Out;
}

/// A generic trait for cryptographic membership structures.
///
/// See `spec.rs` for the guarantees that verified implementations provide.
/// Implementations should call `assert_verified` so that Verus cannot silently skip them.
pub trait Membership: Sized {
    type Element;
    type Commitment;
    type Proof;
    /// Soundness rests entirely on this hash. Ensure it is collision resistant.
    type Hasher: Hasher;

    fn new() -> Self;

    /// Adds `element` to the set, or leaves the set unchanged if it is full.
    fn append(&mut self, element: Self::Element) -> Result<(), Full>;

    fn commit(&self) -> Self::Commitment;

    /// Proves `element`, or returns `None` if it is not in the set.
    fn prove(&self, element: Self::Element) -> Option<Self::Proof>;

    /// Returns true only if `e` is in the set that `c` commits to.
    fn verify(c: &Self::Commitment, e: Self::Element, p: &Self::Proof) -> bool;
}

pub struct Full;

impl std::fmt::Debug for Full {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Full")
    }
}

impl std::fmt::Display for Full {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Full")
    }
}

impl std::error::Error for Full {}
