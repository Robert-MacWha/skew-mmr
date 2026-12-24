mod hasher;

pub use hasher::NaiveHasher;
use membership::{Append, Commit, Digest, Full, Hasher, Insert, Membership, OutOfBounds};
use vstd::prelude::*;

verus! {

pub struct NaiveMembershipSet {
    leaves: Vec<u64>,
}

impl Commit for NaiveMembershipSet {
    type Element = u64;
    type Commitment = Commitment;
    type Key = usize;
    type Hasher = NaiveHasher;

    closed spec fn wf(&self) -> bool {
        self.leaves@.len() <= usize::MAX
    }

    closed spec fn entries(&self) -> IMap<usize, u64> {
        IMap::new(|k: usize| k < self.leaves@.len(), |k: usize| self.leaves@[k as int])
    }

    closed spec fn spec_commit(&self) -> Commitment {
        chain(self.leaves@)
    }

    fn new() -> Self {
        let new = Self { leaves: Vec::new() };
        assert(new.entries() =~= IMap::empty());
        new
    }

    fn commit(&self) -> Commitment {
        chain_exec(&self.leaves)
    }
}

impl Append for NaiveMembershipSet {
    fn append(&mut self, element: u64) -> Result<usize, Full> {
        let key = self.leaves.len();
        if key == usize::MAX {
            return Err(Full);
        }

        self.leaves.push(element);
        assert(self.entries() =~= old(self).entries().insert(key, element));
        Ok(key)
    }
}

impl Insert for NaiveMembershipSet {
    fn insert(&mut self, key: usize, element: u64) -> Result<(), OutOfBounds> {
        if key >= self.leaves.len() {
            return Err(OutOfBounds);
        }

        self.leaves.set(key, element);
        assert(self.entries() =~= old(self).entries().insert(key, element));
        Ok(())
    }
}

impl Membership for NaiveMembershipSet {
    type Proof = Vec<u64>;

    closed spec fn spec_verify(commitment: Commitment, element: u64, proof: Vec<u64>) -> bool {
        chain(proof@) == commitment && proof@.contains(element)
    }

    fn prove(&self, key: &usize) -> Option<(u64, Vec<u64>)> {
        if *key >= self.leaves.len() {
            return None;
        }

        Some((self.leaves[*key], self.leaves.clone()))
    }

    fn verify(commitment: &Commitment, element: &u64, proof: &Vec<u64>) -> bool {
        if !proof.contains(element) {
            return false;
        }

        let ok = same_option(&chain_exec(proof), commitment);
        proof {
            if ok && membership::collision_free::<NaiveHasher>() {
                assert forall|s: Self| s.wf() && #[trigger] s.spec_commit() == *commitment
                    implies s.entries().contains_value(*element) by {
                    chain_injective(proof@, s.leaves@);
                    let i = proof@.index_of(*element);
                    assert(s.entries().contains_key(i as usize));
                    assert(s.entries()[i as usize] == *element);
                }
            }
        }
        ok
    }
}

fn same_option(a: &Commitment, b: &Commitment) -> (same: bool)
    ensures same == (*a == *b),
{
    match (a, b) {
        (Some(a), Some(b)) => a.same(b),
        (None, None) => true,
        _ => false,
    }
}

fn chain_exec(v: &Vec<u64>) -> (c: Commitment)
    ensures c == chain(v@),
{
    let mut c = None;
    for i in 0..v.len()
        invariant c == chain(v@.take(i as int)),
    {
        assert(v@.take(i + 1).drop_last() == v@.take(i as int));
        c = Some(NaiveHasher::hash(&(c, v[i])));
    }
    assert(v@.take(v@.len() as int) == v@);
    c
}

type Commitment = Option<Digest<[u8; 8]>>;

proof fn chain_injective(a: Seq<u64>, b: Seq<u64>)
    requires
        membership::collision_free::<NaiveHasher>(),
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

spec fn chain(s: Seq<u64>) -> Commitment
    decreases s.len(),
{
    if s.len() == 0 {
        None
    } else {
        Some(membership::hash_spec::<NaiveHasher, (Commitment, u64), [u8; 8]>((chain(s.drop_last()), s.last())))
    }
}

}
