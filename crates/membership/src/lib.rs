use vstd::prelude::*;

verus! {

pub uninterp spec fn hash_spec<H, In, Out>(i: In) -> Out;

pub trait Hasher: Sized {
    type In;
    type Out;

    fn hash(i: &Self::In) -> (o: Self::Out)
        ensures o == hash_spec::<Self, Self::In, Self::Out>(*i);
}

/// False for any real hash function. Used as a condition, should never be assumed to hold.
pub open spec fn collision_free<H: Hasher>() -> bool {
    forall|a: H::In, b: H::In| #[trigger] hash_spec::<H, H::In, H::Out>(a) == #[trigger] hash_spec::<H, H::In, H::Out>(b)
        ==> a == b
}

/// A generic trait for cryptographic membership structures
pub trait Membership<E, Commitment, Proof, H: Hasher>: Sized {
    /// Holds for every reachable state.
    spec fn wf(&self) -> bool;
    spec fn elements(&self) -> Set<E>;
    spec fn is_full(&self) -> bool;

    spec fn spec_commit(&self) -> Commitment;
    spec fn spec_verify(c: Commitment, e: E, p: Proof) -> bool;

    fn new() -> (new: Self)
        ensures
            new.wf(),
            new.elements() == Set::empty();

    fn append(&mut self, element: E) -> (r: Result<(), Full>)
        requires
            old(self).wf(),
        ensures
            final(self).wf(),
            r is Ok ==> final(self).elements() == old(self).elements().insert(element),
            r is Err ==> final(self).elements() == old(self).elements();

    fn commit(&self) -> (c: Commitment)
        requires self.wf()
        ensures c == self.spec_commit();

    /// Completeness: every element in the set has a corresponding proof that verifies successfully.
    fn prove(&self, element: E) -> (proof: Option<Proof>)
        requires self.wf()
        ensures
            proof is Some <==> self.elements().contains(element),
            proof matches Some(p) ==> Self::spec_verify(self.spec_commit(), element, p);

    /// Soundness: every valid proof corresponds to an element in the set that committed it.
    fn verify(c: &Commitment, e: E, p: &Proof) -> (ok: bool)
        ensures
            ok == Self::spec_verify(*c, e, *p),
            ok && collision_free::<H>() ==> forall|s: Self|
                s.wf() && #[trigger] s.spec_commit() == *c ==> s.elements().contains(e);
}

pub struct Full;

}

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
