# Skew-MMR Benchmarks

Skew-MMR benchmarks for compute, gas, and constraints.

- [leanIMT](https://github.com/zk-kit/zk-kit.solidity/tree/main/packages/lean-imt)
- [IMT](https://github.com/zk-kit/zk-kit/tree/main/packages/imt)
- [LazyTower](https://github.com/zk-kit/zk-kit.solidity/tree/main/packages/lazytower)

## Insert gas

Gas to insert one member. Uses the original Poseidon implementation from `poseidon-solidity`.

![Insert gas vs members](results/insert_gas.svg)

## Proof constraints

Circom constraints for skew-MMR's [`inclusion.circom`](../circuits/inclusion.circom), zk-kit's `binary-merkle-root` (used by leanIMT and IMT), and zk-kit's `LazyTowerHashChain` with width 4.

![Constraints vs members](results/constraints_vs_members.svg)

![Constraints vs capacity](results/constraints_vs_capacity.svg)

## JS performance

[tinybench](https://github.com/tinylibs/tinybench) using `@zk-kit/imt`, `@zk-kit/lean-imt`, `@zk-kit/lazytower`, [`packages/`](../packages), and `poseidon-lite`.

![JS insert time vs members](results/perf_js_insert.svg)

## Running

From the repo root, in `nix develop`:

```bash
just bench
```
