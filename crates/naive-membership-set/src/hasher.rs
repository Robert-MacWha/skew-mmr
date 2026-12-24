use std::hash::Hash;

use membership::{Digest, Hasher};
use vstd::prelude::*;

verus! {

pub struct NaiveHasher;

impl Hasher for NaiveHasher {
    /// The commitment to the elements so far, then the next element.
    type In = (Option<Digest<[u8; 8]>>, u64);
    type Out = [u8; 8];

    // Trusted: `hash_spec` has no definition for Verus to check this against.
    #[verifier::external_body]
    fn hash(input: &Self::In) -> Digest<[u8; 8]> {
        use std::hash::{DefaultHasher, Hasher};

        let mut hasher = DefaultHasher::new();
        (input.0.as_ref().map(Digest::get), input.1).hash(&mut hasher);
        Digest::new(hasher.finish().to_le_bytes())
    }
}

}
