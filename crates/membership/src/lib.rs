#[cfg(verus_only)]
mod spec;

#[cfg(verus_only)]
pub use spec::*;

pub trait Hasher: Sized {
    type In;
    type Out;

    fn hash(i: &Self::In) -> Self::Out;
}

pub trait Commit: Sized {
    type Element;
    type Commitment;
    type Key;
    type Hasher: Hasher;

    fn new() -> Self;
    fn commit(&self) -> Self::Commitment;
}

pub trait Append: Commit {
    /// Adds `element` to the set, or leaves the set unchanged if it is full.
    fn append(&mut self, element: Self::Element) -> Result<Self::Key, Full>;
}

pub trait Insert: Commit {
    /// Inserts `element` at the given `key`, or leaves the set unchanged if it cannot be inserted.
    fn insert(&mut self, key: Self::Key, element: Self::Element) -> Result<(), OutOfBounds>;
}

pub trait Membership: Commit {
    type Proof;

    /// Proves the element at the given `key`, or returns `None` if the key cannot be proven.
    fn prove(&self, key: &Self::Key) -> Option<(Self::Element, Self::Proof)>;

    /// Returns true only if `e` is in the set that `c` commits to.
    fn verify(c: &Self::Commitment, e: &Self::Element, p: &Self::Proof) -> bool;
}

pub trait KeyedMembership: Commit {
    type KeyedProof;

    /// Proves the element at the given `key`, or returns `None` if the key cannot be proven.
    fn prove_at(&self, key: &Self::Key) -> Option<(Self::Element, Self::KeyedProof)>;

    /// Returns true if `e` is in the set that `c` commits to at the given `key`.
    fn verify_at(
        c: &Self::Commitment,
        key: &Self::Key,
        e: &Self::Element,
        p: &Self::KeyedProof,
    ) -> bool;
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
