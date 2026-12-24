use std::hash::Hash;

use membership::{Full, Hasher, Membership};
#[cfg(verus_only)]
use membership::{collision_free, hash_spec};
use vstd::prelude::*;

verus! {

pub struct NaiveMembershipSet {
    elements: Vec<u64>,
}

pub struct NaiveHasher;

impl Hasher for NaiveHasher {
    /// The hash of the elements so far, or `None` for the first element, then the next element.
    type In = (Option<u64>, u64);
    type Out = u64;

    // Trusted: `hash_spec` has no definition for Verus to check this against.
    #[verifier::external_body]
    fn hash(input: &Self::In) -> Self::Out {
        use std::hash::{DefaultHasher, Hasher};

        let mut hasher = DefaultHasher::new();
        input.hash(&mut hasher);
        hasher.finish()
    }
}

impl Membership for NaiveMembershipSet {
    type Element = u64;
    type Commitment = Option<u64>;
    type Proof = Vec<u64>;
    type Hasher = NaiveHasher;

    closed spec fn wf(&self) -> bool {
        true
    }

    closed spec fn elements(&self) -> Set<u64> {
        self.elements.view().to_set()
    }

    open spec fn is_full(&self) -> bool {
        false
    }

    closed spec fn spec_commit(&self) -> Option<u64> {
        chain(self.elements.view())
    }

    closed spec fn spec_verify(commitment: Option<u64>, element: u64, proof: Vec<u64>) -> bool {
        chain(proof.view()) == commitment && proof.view().contains(element)
    }

    fn new() -> Self {
        Self {
            elements: Vec::new(),
        }
    }

    fn append(&mut self, element: u64) -> Result<(), Full> {
        let ghost s = self.elements.view();
        self.elements.push(element);
        proof {
            broadcast use vstd::seq_lib::lemma_seq_contains_after_push;
            assert(s.push(element).to_set() =~= s.to_set().insert(element));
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

    fn verify(commitment: &Option<u64>, element: u64, proof: &Vec<u64>) -> bool {
        if commitment.is_none() {
            return false;
        }

        if !proof.contains(&element) {
            return false;
        }

        let ok = chain_exec(proof) == *commitment;
        proof {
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

fn chain_exec(v: &Vec<u64>) -> (c: Option<u64>)
    ensures c == chain(v.view())
{
    let mut c = None;
    for i in 0..v.len()
        invariant c == chain(v.view().take(i as int))
    {
        assert(v.view().take(i + 1).drop_last() == v.view().take(i as int));
        c = Some(NaiveHasher::hash(&(c, v[i])));
    }
    assert(v.view().take(v.view().len() as int) == v.view());
    c
}

}
