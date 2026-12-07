import { keccak_256 } from "@noble/hashes/sha3.js";
import { bytesToHex, concatBytes, hexToBytes } from "@noble/hashes/utils.js";
import { poseidon3 } from "poseidon-lite";

export interface Hasher<E> {
  /** The empty element, hashed in place of a leaf's missing children. */
  zero: E;
  /** A collision-resistant hash function that hashes three elements. */
  hash(element: E, left: E, right: E): E;
}

/** Matches `Poseidon(3)` in circuits/inclusion.circom. */
export const poseidonHasher: Hasher<bigint> = {
  zero: 0n,
  hash: (element, left, right) => poseidon3([element, left, right]),
};

/**
 * Matches `keccak256(abi.encode(element, left, right))`, the default `_hash` of
 * contracts/src/SkewMmrWithHistory.sol. Every element is one 32-byte word, read as a
 * big-endian integer.
 */
export const keccakHasher: Hasher<bigint> = {
  zero: 0n,
  hash: (element, left, right) =>
    BigInt(`0x${bytesToHex(keccak_256(concatBytes(word(element), word(left), word(right))))}`),
};

/** Encodes `value` as `abi.encode` does a `uint256`. */
function word(value: bigint): Uint8Array {
  if (value < 0n || value >> 256n !== 0n) throw new RangeError("element exceeds 32 bytes");
  return hexToBytes(value.toString(16).padStart(64, "0"));
}
