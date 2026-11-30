import { writeFileSync } from "node:fs";
import { performance } from "node:perf_hooks";

import { IMT } from "@zk-kit/imt";
import { LazyTowerHashChainProofBuilder } from "@zk-kit/lazytower";
import { LeanIMT } from "@zk-kit/lean-imt";
import { poseidon2 } from "poseidon-lite";
import { Bench } from "tinybench";

import { SkewMmr, poseidonHasher } from "../src/index.ts";

const MEMBERS = 1_024;

interface Subject {
  name: string;
  reset(): void;
  fit(): void;
  insert(): void;
}

function binaryImt(): Subject {
  let tree: IMT;
  let depth: number;
  return {
    name: "IMT",
    reset: () => {
      depth = 1;
      tree = new IMT(poseidon2, depth, 0, 2);
    },
    fit: () => {
      if (tree.leaves.length === 2 ** depth) tree = new IMT(poseidon2, ++depth, 0, 2, tree.leaves);
    },
    insert: () => tree.insert(1n),
  };
}

function leanImt(): Subject {
  let tree: LeanIMT<bigint>;
  return {
    name: "leanIMT",
    reset: () => {
      tree = new LeanIMT((a, b) => poseidon2([a, b]));
    },
    fit: () => { },
    insert: () => tree.insert(1n),
  };
}

function lazyTower(): Subject {
  let tower: ReturnType<typeof LazyTowerHashChainProofBuilder>;
  return {
    name: "LazyTower",
    // H and W match the contract.
    reset: () => {
      tower = LazyTowerHashChainProofBuilder(24, 4, (a: bigint, b: bigint) => poseidon2([a, b]));
    },
    fit: () => { },
    insert: () => tower.add(1n),
  };
}

function skewMmr(): Subject {
  let mmr: SkewMmr<bigint>;
  return {
    name: "skew-MMR",
    reset: () => {
      mmr = new SkewMmr(poseidonHasher, 64);
    },
    fit: () => { },
    insert: () => mmr.append(1n),
  };
}

const bench = new Bench({ time: 0, iterations: MEMBERS });
const inserts: Record<string, number[]> = {};

for (const s of [skewMmr(), leanImt(), binaryImt(), lazyTower()]) {
  const times: number[] = (inserts[s.name] = []);
  bench.add(
    `${s.name},Insert`,
    () => {
      const t = performance.now();
      s.insert();
      times.push(performance.now() - t);
    },
    { beforeAll: s.reset, beforeEach: s.fit },
  );
}

await bench.run();

const names = Object.keys(inserts);
const rows = [`members,${names.join(",")}`];
for (let i = 0; i < MEMBERS; i++) rows.push([i + 1, ...names.map((n) => inserts[n]![i]!.toFixed(5))].join(","));
writeFileSync(new URL("../../bench/results/perf-js-insert.csv", import.meta.url), rows.join("\n") + "\n");
console.table(bench.tasks.map((t) => ({ task: t.name, "mean ms": t.result!.mean })));
