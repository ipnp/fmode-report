# fmode-report

`fmode` reports and normalizes Unix permission bits from octal input. It accepts bare modes like `755`, conventional `0755`, and full `st_mode` values such as `100755`, then masks the file type bits down to the 12 permission bits.

## Behavior

- Parses 1 to 6 octal digits, with an optional `0o` prefix.
- Normalizes to the low 12 bits (`0o7777`).
- Prints the zero-padded octal mode and the `rwx` symbolic form.
- `--check` exits `0` when the input is already normalized, `1` when it needs masking, and `2` on parse errors.
- `--json` emits a compact report with `input`, `octal`, `symbolic`, `normalized`, and `special` fields.
- Rejects values above `0o177777` and any non-octal character.

## Usage

```sh
cargo run -- 0755
cargo run -- 100755 --check
cargo run -- 4755 --json
```

Sample output:

```text
octal 0755  symbolic rwxr-xr-x
```

`100755 --check` prints `100755 -> 0755` and exits `1`. `4755 --json` includes `setuid` in the special list.

## Caveats

- Modes are interpreted as octal; `0o` is accepted but `0x` is not.
- The tool does not read or modify file metadata. It only handles numeric mode strings.
- JSON is assembled manually because the crate has no dependencies.

## Tests

```sh
cargo test
```
