#![cfg_attr(verus_only, feature(proc_macro_hygiene))]

use std::hash::Hash;

use membership::{Full, Hasher, Membership};
#[cfg(verus_only)]
use membership::{MembershipSpec, collision_free, hash_spec};
#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg_attr(verus_only, verus_verify)]
pub struct NaiveMembershipSet {
    elements: Vec<u64>,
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
        Self {
            elements: Vec::new(),
        }
    }

    #[cfg_attr(verus_only, verus_spec)]
    fn append(&mut self, element: u64) -> Result<(), Full> {
        self.elements.push(element);
        #[cfg(verus_only)]
        proof! {
            broadcast use vstd::seq_lib::lemma_seq_contains_after_push;
            assert(self.elements() =~= old(self).elements().insert(element));
        }
        Ok(())
    }

    fn commit(&self) -> Option<u64> {
        chain_exec(&self.elements)
    }

    fn prove(&self, element: u64) -> Option<Vec<u64>> {
        if !self.elements.contains(&element) {
            return None;
        }

        Some(self.elements.clone())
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
                    implies s.elements().contains(element) by {
                    chain_injective(proof.view(), s.elements.view());
                }
            }
        }
        ok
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
verus! {

impl membership::MembershipSpecImpl for NaiveMembershipSet {
    closed spec fn wf(&self) -> bool {
        true
    }

    closed spec fn elements(&self) -> Set<u64> {
        self.elements.view().to_set()
    }

    closed spec fn spec_commit(&self) -> Option<u64> {
        chain(self.elements.view())
    }

    closed spec fn spec_verify(commitment: Option<u64>, element: u64, proof: Vec<u64>) -> bool {
        chain(proof.view()) == commitment && proof.view().contains(element)
    }
}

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
