//! Verus specifications for the traits in this crate.

use vstd::prelude::*;

use crate::{Append, Commit, Full, Hasher, Insert, KeyedMembership, Membership, OutOfBounds};

verus! {

pub uninterp spec fn hash_spec<H, In, Out>(i: In) -> Out;

/// False for any real hash function. Should never be assumed to hold when proving.
pub open spec fn collision_free<H: Hasher>() -> bool {
    forall|a: H::In, b: H::In| #[trigger] hash_spec::<H, H::In, H::Out>(a) == #[trigger] hash_spec::<H, H::In, H::Out>(b)
        ==> a == b
}

#[verifier::external_trait_specification]
pub trait ExHasher: Sized {
    type ExternalTraitSpecificationFor: Hasher;

    type In;
    type Out;

    fn hash(i: &Self::In) -> (o: Self::Out)
        ensures o == hash_spec::<Self, Self::In, Self::Out>(*i);
}

#[verifier::external_trait_specification]
#[verifier::external_trait_extension(CommitSpec via CommitSpecImpl)]
pub trait ExCommit: Sized {
    type ExternalTraitSpecificationFor: Commit;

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
            new.entries() == IMap::empty();

    fn commit(&self) -> (c: Self::Commitment)
        requires self.wf()
        ensures c == self.spec_commit();
}

#[verifier::external_trait_specification]
#[verifier::external_trait_extension(AppendSpec via AppendSpecImpl)]
pub trait ExAppend: Commit {
    type ExternalTraitSpecificationFor: Append;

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

#[verifier::external_trait_specification]
#[verifier::external_trait_extension(InsertSpec via InsertSpecImpl)]
pub trait ExInsert: Commit {
    type ExternalTraitSpecificationFor: Insert;

    fn insert(&mut self, key: Self::Key, element: Self::Element) -> (r: Result<(), OutOfBounds>)
        requires
            old(self).wf(),
        ensures
            final(self).wf(),
            old(self).entries().contains_key(key) ==> r is Ok,
            r is Ok ==> final(self).entries() == old(self).entries().insert(key, element),
            r is Err ==> final(self).entries() == old(self).entries();
}

#[verifier::external_trait_specification]
#[verifier::external_trait_extension(MembershipSpec via MembershipSpecImpl)]
pub trait ExMembership: Commit {
    type ExternalTraitSpecificationFor: Membership;

    type Proof;

    spec fn spec_verify(c: Self::Commitment, e: Self::Element, p: Self::Proof) -> bool;

    /// Completeness: Every element in the set has a corresponding proof that verifies successfully.
    fn prove(&self, key: &Self::Key) -> (proof: Option<(Self::Element, Self::Proof)>)
        requires self.wf()
        ensures
            proof is Some <==> self.entries().contains_key(*key),
            proof matches Some((e, _)) ==> e == self.entries()[*key],
            proof matches Some((e, p)) ==> Self::spec_verify(self.spec_commit(), e, p);

    /// Soundness: Every valid proof corresponds to an element in the set that committed it.
    ///
    /// Assumes collision-free hashing for soundness guarantees.
    fn verify(c: &Self::Commitment, e: &Self::Element, p: &Self::Proof) -> (ok: bool)
        ensures
            ok == Self::spec_verify(*c, *e, *p),
            ok && collision_free::<Self::Hasher>() ==> forall|s: Self|
                s.wf() && #[trigger] s.spec_commit() == *c ==> s.entries().contains_value(*e);
}

#[verifier::external_trait_specification]
#[verifier::external_trait_extension(KeyedMembershipSpec via KeyedMembershipSpecImpl)]
pub trait ExKeyedMembership: Commit {
    type ExternalTraitSpecificationFor: KeyedMembership;

    type KeyedProof;

    spec fn spec_verify_at(c: Self::Commitment, key: Self::Key, e: Self::Element, p: Self::KeyedProof) -> bool;

    fn prove_at(&self, key: &Self::Key) -> (proof: Option<(Self::Element, Self::KeyedProof)>)
        requires self.wf()
        ensures
            proof is Some <==> self.entries().contains_key(*key),
            proof matches Some((e, _)) ==> e == self.entries()[*key],
            proof matches Some((e, p)) ==> Self::spec_verify_at(self.spec_commit(), *key, e, p);

    fn verify_at(c: &Self::Commitment, key: &Self::Key, e: &Self::Element, p: &Self::KeyedProof) -> (ok: bool)
        ensures
            ok == Self::spec_verify_at(*c, *key, *e, *p),
            ok && collision_free::<Self::Hasher>() ==> forall|s: Self|
                s.wf() && #[trigger] s.spec_commit() == *c ==> s.entries().contains_pair(*key, *e);
}


#[verifier::external_type_specification]
pub struct ExFull(Full);

#[verifier::external_type_specification]
pub struct ExOutOfBounds(OutOfBounds);

}
