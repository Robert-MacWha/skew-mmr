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

    /// Proves the element at the given `index`, or returns `None` if the index cannot be proven.
    fn prove(&self, index: usize) -> Option<(Self::Element, Self::Proof)>;

    /// Returns true only if `e` is in the set that `c` commits to.
    fn verify(c: &Self::Commitment, e: Self::Element, p: &Self::Proof) -> bool;
}

/// Extension of `Membership` for membership structures that support updating elements.
pub trait UpdatableMembership: Membership {
    /// Updates the element at the given `index` to the new `element`.
    fn update(&mut self, index: usize, element: Self::Element) -> Result<(), OutOfBounds>;
}

pub struct Full;
pub struct OutOfBounds;

impl std::fmt::Debug for Full {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Full")
    }
}

impl std::fmt::Debug for OutOfBounds {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "OutOfBounds")
    }
}

impl std::fmt::Display for Full {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Full")
    }
}

impl std::fmt::Display for OutOfBounds {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "OutOfBounds")
    }
}

impl std::error::Error for Full {}
impl std::error::Error for OutOfBounds {}
