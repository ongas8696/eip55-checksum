# eip55-checksum

EIP-55 checksum casing for 20-byte Ethereum hex addresses. Keccak-256 is implemented in-tree with no crates and no network calls.

## Behavior

- Accepts `0x`, `0X`, or bare 40-character hex input.
- Trims surrounding whitespace before parsing.
- Normalizes to lowercase before hashing.
- Uppercases a letter when the matching hash nibble is 8 or higher.
- Rejects empty input, wrong lengths, and non-hex characters.
- Prints one canonical `0x` address per successful run.

## Usage

```sh
cargo run -- checksum 0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359
```

Output:

```text
0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359
```

## Notes

- The checksum is case-sensitive by definition; mixed-case input is re-hashed, not trusted.
- `0X` is accepted as a convenience, but output always uses lowercase `0x`.
- The CLI is one-shot: command, address, exit.
- There is no ENS lookup, chain detection, or remote RPC.

## Tests

```sh
cargo test
```

Known EIP-55 vectors are in `src/checksum.rs`. The empty-string Keccak vector is in `src/keccak.rs`.
