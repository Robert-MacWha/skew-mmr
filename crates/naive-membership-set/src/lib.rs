#![cfg_attr(verus_only, feature(proc_macro_hygiene))]

use std::hash::Hash;

use membership::{Full, Hasher, Membership, OutOfBounds, UpdatableMembership};
#[cfg(verus_only)]
use membership::{MembershipSpec, collision_free, hash_spec};
#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg_attr(verus_only, verus_verify)]
pub struct NaiveMembershipSet {
    leaves: Vec<u64>,
}

#[cfg_attr(verus_only, verus_verify)]
pub struct NaiveHasher;

#[cfg_attr(verus_only, verus_verify)]
impl Hasher for NaiveHasher {
    /// The hash of the elements so far, or `None` for the first element, then the next element.
    type In = (Option<u64>, u64);
    type Out = u64;

    // Trusted: `hash_spec` has no definition for Verus to check this against.
    #[cfg_attr(verus_only, verus_verify(external_body))]
    fn hash(input: &Self::In) -> Self::Out {
        use std::hash::{DefaultHasher, Hasher};

        let mut hasher = DefaultHasher::new();
        input.hash(&mut hasher);
        hasher.finish()
    }
}

#[cfg_attr(verus_only, verus_verify)]
impl Membership for NaiveMembershipSet {
    type Element = u64;
    type Commitment = Option<u64>;
    type Proof = Vec<u64>;
    type Hasher = NaiveHasher;

    fn new() -> Self {
        Self { leaves: Vec::new() }
    }

    #[cfg_attr(verus_only, verus_spec)]
    fn append(&mut self, element: u64) -> Result<(), Full> {
        self.leaves.push(element);
        Ok(())
    }

    fn commit(&self) -> Option<u64> {
        chain_exec(&self.leaves)
    }

    fn prove(&self, index: usize) -> Option<(u64, Vec<u64>)> {
        if index >= self.leaves.len() {
            return None;
        }

        Some((self.leaves[index], self.leaves.clone()))
    }

    #[cfg_attr(verus_only, verus_spec)]
    fn verify(commitment: &Option<u64>, element: u64, proof: &Vec<u64>) -> bool {
        if commitment.is_none() {
            return false;
        }

        if !proof.contains(&element) {
            return false;
        }

        let ok = chain_exec(proof) == *commitment;
        #[cfg(verus_only)]
        proof! {
            if ok && collision_free::<NaiveHasher>() {
                assert forall|s: Self| s.wf() && #[trigger] s.spec_commit() == *commitment
                    implies s.leaves().contains(element) by {
                    chain_injective(proof.view(), s.leaves.view());
                }
            }
        }
        ok
    }
}

#[cfg_attr(verus_only, verus_verify)]
impl UpdatableMembership for NaiveMembershipSet {
    #[cfg_attr(verus_only, verus_spec)]
    fn update(&mut self, index: usize, element: Self::Element) -> Result<(), OutOfBounds> {
        if index >= self.leaves.len() {
            return Err(OutOfBounds);
        }
        self.leaves[index] = element;
        Ok(())
    }
}

#[cfg_attr(verus_only, verus_spec(c =>
    ensures c == chain(v.view()),
))]
fn chain_exec(v: &Vec<u64>) -> Option<u64> {
    let mut c = None;
    #[cfg_attr(verus_only, verus_spec(
        invariant c == chain(v.view().take(i as int)),
    ))]
    for i in 0..v.len() {
        #[cfg(verus_only)]
        proof! {
            assert(v.view().take(i + 1).drop_last() == v.view().take(i as int));
        }
        c = Some(NaiveHasher::hash(&(c, v[i])));
    }
    #[cfg(verus_only)]
    proof! {
        assert(v.view().take(v.view().len() as int) == v.view());
    }
    c
}

#[cfg(verus_only)]
const _: () = membership::assert_verified::<NaiveMembershipSet>();

#[cfg(verus_only)]
const _: () = membership::assert_updatable_verified::<NaiveMembershipSet>();

#[cfg(verus_only)]
verus! {

impl membership::MembershipSpecImpl for NaiveMembershipSet {
    closed spec fn wf(&self) -> bool {
        true
    }

    closed spec fn leaves(&self) -> Seq<u64> {
        self.leaves.view()
    }

    closed spec fn spec_commit(&self) -> Option<u64> {
        chain(self.leaves.view())
    }

    closed spec fn spec_verify(commitment: Option<u64>, element: u64, proof: Vec<u64>) -> bool {
        chain(proof.view()) == commitment && proof.view().contains(element)
    }
}

impl membership::UpdatableMembershipSpecImpl for NaiveMembershipSet {}

proof fn chain_injective(a: Seq<u64>, b: Seq<u64>)
    requires
        collision_free::<NaiveHasher>(),
        chain(a) == chain(b),
    ensures a == b,
    decreases a.len(),
{
    if a.len() == 0 {
        assert(b.len() == 0);
    } else {
        chain_injective(a.drop_last(), b.drop_last());
        assert(a == a.drop_last().push(a.last()));
        assert(b == b.drop_last().push(b.last()));
    }
}

spec fn chain(s: Seq<u64>) -> Option<u64> {
    decreases(s.len());
    if s.len() == 0 {
        None
    } else {
        Some(hash_spec::<NaiveHasher, (Option<u64>, u64), u64>(((chain(s.drop_last())), s.last())))
    }
}

}
