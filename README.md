# jmin-rs

`jmin` removes insignificant whitespace from JSON without parsing values into a map, so object keys stay in input order. It streams through a `BufReader` and writes through a `BufWriter`.

## Run it

```sh
cargo build --release
./target/release/jmin sample.json --out sample.min.json
```

Input:

```json
{
  "region": "eu-west-1",
  "checks": [
    { "name": "cpu", "ok": true },
    { "name": "disk", "ok": false }
  ]
}
```

Output:

```json
{"region":"eu-west-1","checks":[{"name":"cpu","ok":true},{"name":"disk","ok":false}]}
```

The command writes nothing on success. Use `-` for stdin or stdout.

```sh
cat sample.json | ./target/release/jmin - --out -
```

## How it works

The scanner tracks whether it is inside a JSON string. Whitespace is dropped only outside strings; escaped quotes and backslashes are preserved. The bytes are copied in chunks, so large inputs do not need to be held in memory.

This is a lexical minifier, not a schema validator. It rejects unterminated strings but does not repair malformed JSON.

## Options

| Option | Meaning |
| --- | --- |
| `<input>` | Input path, or `-` for stdin |
| `-o, --out <path>` | Output path, or `-` for stdout (default stdout) |
| `-h, --help` | Print usage |

Exit codes: `0` success, `2` usage or I/O error.

## Project layout

```text
src/lib.rs      streaming minifier
src/main.rs     CLI and file handling
tests/minify.rs byte-level behaviour
```

## Development

```sh
cargo test
cargo check --all-targets
```

Tests cover whitespace inside strings, escaped quotes, key order, and unterminated input. No third-party crates are used.

## Limits

- Does not validate numbers, duplicate keys, or full JSON grammar.
- Refuses to overwrite the input path with `--out`.
- Works on bytes; invalid UTF-8 is passed through unchanged.

## License

MIT. See `LICENSE`.
