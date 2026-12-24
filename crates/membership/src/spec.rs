//! Verus specifications for the traits in this crate.

use vstd::prelude::*;

use crate::{Full, Hasher, Membership, OutOfBounds, UpdatableMembership};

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

/// Implementations define the `spec fn`s through `MembershipSpecImpl`.
#[verifier::external_trait_specification]
#[verifier::external_trait_extension(MembershipSpec via MembershipSpecImpl)]
pub trait ExMembership: Sized {
    type ExternalTraitSpecificationFor: Membership;

    type Element;
    type Commitment;
    type Proof;
    type Hasher: Hasher;

    /// Holds for every reachable state.
    spec fn wf(&self) -> bool;
    spec fn leaves(&self) -> Seq<Self::Element>;

    spec fn spec_commit(&self) -> Self::Commitment;
    spec fn spec_verify(c: Self::Commitment, e: Self::Element, p: Self::Proof) -> bool;

    fn new() -> (new: Self)
        ensures
            new.wf(),
            new.leaves() == Seq::<Self::Element>::empty();

    fn append(&mut self, element: Self::Element) -> (r: Result<(), Full>)
        requires
            old(self).wf(),
        ensures
            final(self).wf(),
            r is Ok ==> final(self).leaves() == old(self).leaves().push(element),
            r is Err ==> final(self).leaves() == old(self).leaves();

    fn commit(&self) -> (c: Self::Commitment)
        requires self.wf()
        ensures c == self.spec_commit();

    /// Every element in the set has a corresponding proof that verifies successfully.
    fn prove(&self, index: usize) -> (proof: Option<(Self::Element, Self::Proof)>)
        requires self.wf()
        ensures
            proof is Some <==> index < self.leaves().len(),
            proof matches Some((e, _)) ==> e == self.leaves().index(index as int),
            proof matches Some((e, p)) ==> Self::spec_verify(self.spec_commit(), e, p);

    /// Every valid proof corresponds to an element in the set that committed it.
    ///
    /// Assumes collision-free hashing for soundness guarantees.
    fn verify(c: &Self::Commitment, e: Self::Element, p: &Self::Proof) -> (ok: bool)
        ensures
            ok == Self::spec_verify(*c, e, *p),
            ok && collision_free::<Self::Hasher>() ==> forall|s: Self|
                s.wf() && #[trigger] s.spec_commit() == *c ==> s.leaves().contains(e);
}

#[verifier::external_trait_specification]
#[verifier::external_trait_extension(UpdatableMembershipSpec via UpdatableMembershipSpecImpl)]
pub trait ExUpdatableMembership: Membership {
    type ExternalTraitSpecificationFor: UpdatableMembership;

    /// Every element in the set can be updated with a new element at a given index.
    fn update(&mut self, index: usize, element: Self::Element) -> (r: Result<(), OutOfBounds>)
        requires
            old(self).wf(),
        ensures
            final(self).wf(),
            r is Ok <==> index < old(self).leaves().len(),
            r is Ok ==> final(self).leaves() == old(self).leaves().update(index as int, element),
            r is Err ==> final(self).leaves() == old(self).leaves();
}


#[verifier::external_type_specification]
pub struct ExFull(Full);

#[verifier::external_type_specification]
pub struct ExOutOfBounds(OutOfBounds);

}

/// Fails to compile unless `M` implements `MembershipSpecImpl`.
pub const fn assert_verified<M: MembershipSpecImpl>() {}

/// Fails to compile unless `M` implements `UpdatableMembershipSpecImpl`.
pub const fn assert_updatable_verified<M: UpdatableMembershipSpecImpl>() {}
