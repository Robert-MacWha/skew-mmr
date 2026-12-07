# @skew-mmr/contracts

Solidity implementation of the skew-MMR accumulator.

```solidity
import {LibSkewMmr} from "skew-mmr/lib/LibSkewMmr.sol";
```

`SkewMmrWithHistory` hashes nodes as `keccak256(abi.encode(element, left, right))` unless `_hash` is overridden. `KeccakHasher` in the Rust crate (feature `keccak`) and `keccakHasher` in `@skew-mmr/core` compute the same hash.

Foundry does not read `package.json`; add a remapping:
`skew-mmr/=node_modules/@skew-mmr/contracts/src/`. Requires solc `^0.8.13`.
