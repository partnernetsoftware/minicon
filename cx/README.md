# MiniCon in cx

The cx rewrite of MiniCon, built in parallel with the Rust product. The Rust
build stays the shipped product until the cx build reaches parity on a given
machine. Plan, phases and task tree:
`partnernetsoftware/company-dev-hub` `docs/products/minicon-cx-rewrite-plan.md`.

Rules for this directory:

- Nothing third-party. Everything comes from cx.com and cx-pkgs; only OS
  interfaces are outside cx.
- A cx defect is fixed in cx or cx-pkgs, never worked around here. It is filed
  as a new gap in the plan and the task waits for it.
- `cx.lock.tsv` pins the cx.com release and the cx-pkgs commit; bump the pin as
  the first commit of a task that needs a newer fix.

## Layout

| Path | What |
| --- | --- |
| `cx.lock.tsv` | cx.com version + cx-pkgs commit |
| `cxroot.tsv` | module roots (`P` rows resolve in `CX_PKGS`) |
| `tests/parity.cx` | parity driver: runs case scripts against any MiniCon binary through `minicon cli` |
| `tests/parity/cases/*.case` | ported cases (`s*` headless, `g*` need an attached window) |
| `tests/parity-cases.tsv` | every Rust product test, its first cx milestone and its ported case |

## Run the parity driver

From the repository root, with `cx.com` at the pinned version and `CX_PKGS`
pointing at a cx-pkgs checkout of the pinned commit:

```sh
cx.com cx/tests/parity.cx -- --bin <minicon binary> \
  --wrap xvfb-run --wrap -a --dir /tmp/minicon-parity cx/tests/parity/cases/*.case
```

`--wrap` prefixes the host start (Linux CI needs a display for GUI-tagged cases).
Exit 0 means every case passed. CI: `.github/workflows/cx-parity.yml`.

## Case script

One step per line; `#` starts a comment.

| Step | Meaning |
| --- | --- |
| `start ARGS...` | start `[wrap] BIN --headless --control EP ARGS`, wait until `cli list-tabs` answers (15 s) |
| `cli ARGS...` | run `BIN cli --control EP ARGS`; keep exit code and output |
| `rc N` | last exit code is N |
| `has TEXT` / `lacks TEXT` | last output contains / does not contain TEXT (rest of line) |
| `poll MS TEXT` | re-run the last `cli` every 100 ms until its output has TEXT |
| `sleep MS` | pause |
| `stop` | `close-window`, then kill the host's process group |

Arguments split on blanks, `"..."` groups, escapes `\r \n \t \e \\ \" \s`.
Before trusting a new case, break its expectation once and watch it fail.
