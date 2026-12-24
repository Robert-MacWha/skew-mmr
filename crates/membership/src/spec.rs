//! Verus specifications for the traits in this crate.

use vstd::prelude::*;

use crate::{Full, Hasher, Membership};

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

/// Implementations define the `spec fn`s through `MembershipSpecImpl`. Callers use them through
/// `MembershipSpec`.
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
    spec fn elements(&self) -> Set<Self::Element>;

    spec fn spec_commit(&self) -> Self::Commitment;
    spec fn spec_verify(c: Self::Commitment, e: Self::Element, p: Self::Proof) -> bool;

    fn new() -> (new: Self)
        ensures
            new.wf(),
            new.elements() == Set::<Self::Element>::empty();

    fn append(&mut self, element: Self::Element) -> (r: Result<(), Full>)
        requires
            old(self).wf(),
        ensures
            final(self).wf(),
            r is Ok ==> final(self).elements() == old(self).elements().insert(element),
            r is Err ==> final(self).elements() == old(self).elements();

    fn commit(&self) -> (c: Self::Commitment)
        requires self.wf()
        ensures c == self.spec_commit();

    /// Completeness: every element in the set has a corresponding proof that verifies successfully.
    fn prove(&self, element: Self::Element) -> (proof: Option<Self::Proof>)
        requires self.wf()
        ensures
            proof is Some <==> self.elements().contains(element),
            proof matches Some(p) ==> Self::spec_verify(self.spec_commit(), element, p);

    /// Soundness: every valid proof corresponds to an element in the set that committed it.
    ///
    /// Assumes collision-free hashing for soundness guarantees.
    fn verify(c: &Self::Commitment, e: Self::Element, p: &Self::Proof) -> (ok: bool)
        ensures
            ok == Self::spec_verify(*c, e, *p),
            ok && collision_free::<Self::Hasher>() ==> forall|s: Self|
                s.wf() && #[trigger] s.spec_commit() == *c ==> s.elements().contains(e);
}

#[verifier::external_type_specification]
pub struct ExFull(Full);

}

/// Fails to compile unless `M` implements `MembershipSpecImpl`.
pub const fn assert_verified<M: MembershipSpecImpl>() {}
