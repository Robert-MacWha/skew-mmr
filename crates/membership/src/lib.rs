use vstd::prelude::*;

verus! {

pub uninterp spec fn hash_spec<H, In, Out>(i: In) -> Digest<Out>;

/// Models a collision-free hash function.
///
/// False for any real hash function, but safe to assume in proofs. Since `Digest`
/// is opaque Verus cannot refute it, so nothing can be proven false from it.
pub open spec fn collision_free<H: Hasher>() -> bool {
    forall|a: H::In, b: H::In| #[trigger] hash_spec::<H, H::In, H::Out>(a) == #[trigger] hash_spec::<H, H::In, H::Out>(b)
        ==> a == b
}

pub trait Hasher: Sized {
    type In;
    type Out;

    fn hash(i: &Self::In) -> (o: Digest<Self::Out>)
        ensures o == hash_spec::<Self, Self::In, Self::Out>(*i);
}

pub trait Commit: Sized {
    type Element;
    type Commitment;
    type Key;
    type Hasher: Hasher;

    /// Holds for every reachable state.
    spec fn wf(&self) -> bool;

    spec fn entries(&self) -> IMap<Self::Key, Self::Element>;

    spec fn spec_commit(&self) -> Self::Commitment;

    fn new() -> (new: Self)
        ensures
            new.wf(),
            new.entries() == IMap::<Self::Key, Self::Element>::empty();

    fn commit(&self) -> (c: Self::Commitment)
        requires self.wf()
        ensures c == self.spec_commit();
}

pub trait Append: Commit {
    /// Adds `element` to the set, or leaves the set unchanged if it is full.
    fn append(&mut self, element: Self::Element) -> (r: Result<Self::Key, Full>)
        requires
            old(self).wf(),
        ensures
            final(self).wf(),
            r matches Ok(k) ==> {
                &&& !old(self).entries().contains_key(k)
                &&& final(self).entries() == old(self).entries().insert(k, element)
            },
            r is Err ==> final(self).entries() == old(self).entries();
}

pub trait Insert: Commit {
    /// Inserts `element` at the given `key`, or leaves the set unchanged if it cannot be inserted.
    fn insert(&mut self, key: Self::Key, element: Self::Element) -> (r: Result<(), OutOfBounds>)
        requires
            old(self).wf(),
        ensures
            final(self).wf(),
            old(self).entries().contains_key(key) ==> r is Ok,
            r is Ok ==> final(self).entries() == old(self).entries().insert(key, element),
            r is Err ==> final(self).entries() == old(self).entries();
}

pub trait Membership: Commit {
    type Proof;

    spec fn spec_verify(c: Self::Commitment, e: Self::Element, p: Self::Proof) -> bool;

    /// Proves the element at the given `key`, or returns `None` if the key cannot be proven.
    ///
    /// Completeness: Every element in the set has a corresponding proof that verifies successfully.
    fn prove(&self, key: &Self::Key) -> (proof: Option<(Self::Element, Self::Proof)>)
        requires self.wf()
        ensures
            proof is Some <==> self.entries().contains_key(*key),
            proof matches Some((e, _)) ==> e == self.entries()[*key],
            proof matches Some((e, p)) ==> Self::spec_verify(self.spec_commit(), e, p);

    /// Returns true only if `e` is in the set that `c` commits to.
    ///
    /// Soundness: Every valid proof corresponds to an element in the set that committed it,
    /// assuming collision-free hashing.
    fn verify(c: &Self::Commitment, e: &Self::Element, p: &Self::Proof) -> (ok: bool)
        ensures
            ok == Self::spec_verify(*c, *e, *p),
            ok && collision_free::<Self::Hasher>() ==> forall|s: Self|
                s.wf() && #[trigger] s.spec_commit() == *c ==> s.entries().contains_value(*e);
}

pub trait KeyedMembership: Commit {
    type KeyedProof;

    spec fn spec_verify_at(c: Self::Commitment, key: Self::Key, e: Self::Element, p: Self::KeyedProof) -> bool;

    /// Proves the element at the given `key`, or returns `None` if the key cannot be proven.
    fn prove_at(&self, key: &Self::Key) -> (proof: Option<(Self::Element, Self::KeyedProof)>)
        requires self.wf()
        ensures
            proof is Some <==> self.entries().contains_key(*key),
            proof matches Some((e, _)) ==> e == self.entries()[*key],
            proof matches Some((e, p)) ==> Self::spec_verify_at(self.spec_commit(), *key, e, p);

    /// Returns true only if `e` is in the set that `c` commits to at the given `key`.
    ///
    /// Soundness: as for `Membership::verify`, but for the element at `key`.
    fn verify_at(c: &Self::Commitment, key: &Self::Key, e: &Self::Element, p: &Self::KeyedProof) -> (ok: bool)
        ensures
            ok == Self::spec_verify_at(*c, *key, *e, *p),
            ok && collision_free::<Self::Hasher>() ==> forall|s: Self|
                s.wf() && #[trigger] s.spec_commit() == *c ==> s.entries().contains_pair(*key, *e);
}

/// A hash output, which can only be built from bytes.
///
/// Opaque to Verus so that it cannot count the digests and refute `collision_free`.
#[verifier::external_body]
#[verifier::reject_recursive_types(T)]
pub struct Digest<T>(T);

impl<const N: usize> Digest<[u8; N]> {
    #[verifier::external_body]
    pub fn new(out: [u8; N]) -> Self {
        Digest(out)
    }

    #[verifier::external_body]
    pub fn get(&self) -> &[u8; N] {
        &self.0
    }

    #[verifier::external_body]
    pub fn same(&self, other: &Self) -> (same: bool)
        ensures same == (*self == *other),
    {
        self.0 == other.0
    }
}

pub struct Full;

pub struct OutOfBounds;

}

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
