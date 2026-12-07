# @skew-mmr/core

Reference TypeScript implementation of the skew-MMR accumulator.

```ts
import { SkewMmr, verify, poseidonHasher } from "@skew-mmr/core";
```

`poseidonHasher` matches `Poseidon(3)` in `@skew-mmr/circuits`. `keccakHasher` matches the default `_hash` of `SkewMmrWithHistory` in `@skew-mmr/contracts`, with every element a 32-byte word held as a `bigint`.
