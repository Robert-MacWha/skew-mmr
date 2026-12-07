import assert from "node:assert/strict";
import { describe, test } from "node:test";

import { keccakHasher } from "../src/hasher.ts";
import { SkewMmr } from "../src/mmr.ts";
import { verify } from "../src/proof.ts";

const TOP = 1n << 255n;
const MAX = (1n << 256n) - 1n;
const MIXED = 0x0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdefn;

describe("keccakHasher", () => {
  /**
   * `keccak256(abi.encode(element, left, right))`, as `cast keccak` computes it. The Rust
   * `KeccakHasher` pins the same vectors.
   */
  test("matches the contract's default hash", () => {
    const vectors: [bigint, bigint, bigint, bigint][] = [
      [0n, 0n, 0n, 0x46700b4d40ac5c35af2c22dda2787a91eb567b06c924a8fb8ae9a05b20c08c21n],
      [1n, 0n, 0n, 0x255ace0592d6d0057743ec81f2494d71fe5466986a2fd6f28c632dc1ef83d48bn],
      [1n, 2n, 3n, 0x6e0c627900b24bd432fe7b1f713f1b0744091a646a9fe4a65a18dfed21f2949cn],
      [TOP, MAX, MIXED, 0x803fc66c9572e7fc9f5405dbb49e336f9bb94c89cac1ebe7ff0f71b03b6e583bn],
    ];

    for (const [element, left, right, expected] of vectors) {
      assert.equal(keccakHasher.hash(element, left, right), expected);
    }
  });

  /** The roots the Rust `SkewMmr` and `SkewMmrWithHistory.sol` hold after appending 1 to 10. */
  test("builds the contract's frontier", () => {
    const accumulator = new SkewMmr(keccakHasher, 42);
    for (let i = 1n; i <= 10n; i++) {
      accumulator.append(i);
    }

    assert.deepEqual(accumulator.roots(), [
      0x43490c9c9b4dd9653607efdd4cbada505251bb0a734b7ddde6d468cf2389faban,
      0xf16c723f48d1301f1ca4123117995928083f234ef316db71525998bdae284de7n,
    ]);
    for (let i = 0; i < 10; i++) {
      assert.ok(verify(keccakHasher, accumulator.prove(i)), `element ${i}`);
    }
  });

  test("rejects an element wider than a word", () => {
    assert.throws(() => keccakHasher.hash(MAX + 1n, 0n, 0n), RangeError);
    assert.throws(() => keccakHasher.hash(0n, -1n, 0n), RangeError);
  });
});
