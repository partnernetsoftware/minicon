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
| `minicon.cx`, `src/*.cx` | the cx MiniCon. M1 so far: headless host (`src/host.cx`: poll loop, unix-socket control endpoint, cli and mux verbs), tabs on a pty with a pkgs/vt screen (`src/tab.cx`), the `cli`/`mux` client (`src/client.cx`), the internal control wire (`src/wire.cx`) |
| `src/keymap.cx`, `src/composer.cx` | the input area's key table and editing rules (port of `minicon-core` keymap.rs / composer.rs); `tests/check-keymap.cx` (16) and `tests/check-composer.cx` (59) are the Rust unit tests 1:1 |
| `src/config.cx` | the preferences file `minicon.json` (port of Rust `config_from_bytes` / `config_document` / `write_config_to` and the `minicon-core` config codec): `$MINICON_CONFIG_DIR` or `~/.config`, CLI flags over the file over 80x24, `term` becomes the child's TERM. `tests/check-config.cx` runs the 26 Rust tests and diffs 1547 inputs against what Rust writes (`tests/config/rust-oracle.tsv`, made by `tests/config/oracle/`); 3 rows are gap G24 (`tests/config/known-gaps.tsv`) |
| `src/workspace.cx` | the tab tree: ids never reused, preorder rows with depths, children promoted on close, branch moves checked on a copy against a topology revision (port of Rust `workspace.rs`); `tests/check-workspace.cx` is its 17 Rust tests 1:1 |
| `cx.lock.tsv` | cx.com version + cx-pkgs commit |
| `cxroot.tsv` | module roots (`P` rows resolve in `CX_PKGS`) |
| `tests/parity.cx` | parity driver: runs case scripts against any MiniCon binary through `minicon cli` |
| `tests/parity/cases/*.case` | ported cases (`s*` headless, `g*` need an attached window); Unix shell |
| `tests/parity/cases-cx/*.case` | cx-only cases: Rust 0.2.26 fails them through the public CLI (`s20`: close-tab leaves a background child running) or cannot run them headless yet (`s21`: resize in cells); each says why in its header |
| `tests/parity/cases-win/*.case` | Windows twins using `cmd.exe` (`s05`-`s08` run unchanged on Windows) |
| `tests/parity-cases.tsv` | every Rust product test, its first cx milestone and its ported case |
| `tests/vt/traces.tsv`, `traces/*.raw`, `expected/*.txt` | VT trace corpus: raw PTY bytes (32 synthetic escape-family traces, 7 recorded real programs) and the Rust 0.2.26 `capture-pane` dump of each |
| `tests/vt-replay.cx` | M1 T1.1: replays the same corpus through cx-pkgs `pkgs/vt` (no MiniCon binary) and compares screens |
| `tests/vt/cx-deviations.tsv`, `expected-cx/*.txt` | traces where Rust 0.2.26 is wrong and the cx build follows xterm; the replay compares these against `expected-cx/` |
| `tests/vt/known-gaps.tsv` | traces the cx build cannot match yet, each naming the cx-pkgs gap; KNOWN when still different, FIXED (fails) once they match |
| `bench/baseline.tsv` | Rust 0.2.26 RSS / flood / resize numbers the cx build is reported against |

## Run the parity driver

From the repository root, with `cx.com` at the pinned version and `CX_PKGS`
pointing at a cx-pkgs checkout of the pinned commit:

```sh
cx.com cx/tests/parity.cx -- --bin <minicon binary> \
  --wrap xvfb-run --wrap -a --dir /tmp/minicon-parity cx/tests/parity/cases/*.case
```

VT corpus: add `--vt cx/tests/vt` (and `--record` to rewrite `expected/` from a
build; record only from the Rust build). Each trace is the tab's only program
(`/bin/cat` of the raw file) and its final screen is compared byte for byte.

Build and test the cx MiniCon (no display needed):

```sh
cx.com -b lnx/x86_64 cx/minicon.cx -o /tmp/minicon-cx
cx.com cx/tests/parity.cx -- --bin /tmp/minicon-cx --dir /tmp/p cx/tests/parity/cases/*.case
cx.com cx/tests/parity.cx -- --bin /tmp/minicon-cx --dir /tmp/pv --cx --vt cx/tests/vt
```

`--cx` compares the traces in `cx-deviations.tsv` with `expected-cx/` and reports `known-gaps.tsv`
traces as KNOWN. Window (M3, X11 only so far): `attach-gui` opens it when a display is reachable
(else answers `"attached": false` with the reason, and every session keeps running headless);
`detach-gui` closes it; `screenshot-pane --output PATH` writes the presented frame as a PNG;
`resize-window --width/--height` takes pixels with a window, `--cols/--rows` always. Keys typed in
the window go to the active tab. Fonts: `MINICON_FONT`, then DejaVu Sans Mono and the usual
system paths. Window cases: `xvfb-run -a cx.com cx/tests/parity.cx -- --bin B cx/tests/parity/cases-gui/*.case`.
`send-ui-keys` injects keys on the typed-key path. Pointer (`cx/src/mouse.cx`): `send-mouse`,
`send-ui-mouse`, `send-wheel` and `cancel-pointer` take the physical pointer path: mouse reports
(X10, UTF-8, SGR) when the program asked, else selection (drag, double click word, triple click
row; copied to the clipboard), right click copy or paste, wheel through scrollback or as cursor
keys on the alternate screen. The frame shows the DECSCUSR cursor style (block, underline, bar;
odd styles blink every 530 ms like Rust), the selection and the scrollback view. `send-wheel --ctrl` zooms the font (8 to 36
px) and regrids. `perf-stats` / `reset-perf-stats` count frames, render and present time, pixels,
pty bytes and requests under Rust's field names. `send-ui-ime` and `ui-snapshot` (Rust host UI
geometry, M4) still refuse.
Tabs open their pty slave with `sy_pty_slave` (O_NOCTTY, G23), so a host started as a session
leader (`setsid minicon ...`) keeps no controlling terminal.

cx build of the screen model: `cx.com cx/tests/vt-replay.cx -- cx/tests/vt [NAME...]`.

`--wrap` prefixes the host start (Linux CI needs a display for GUI-tagged cases).
Exit 0 means every case passed. CI: `.github/workflows/cx-parity.yml`.

## Case script

One step per line; `#` starts a comment.

| Step | Meaning |
| --- | --- |
| `start ARGS...` | start `[wrap] BIN --headless --control EP ARGS`, wait until `cli list-tabs` answers (15 s) |
| `cli ARGS...` | run `BIN cli --control EP ARGS`; keep exit code and output |
| `run ARGS...` | run `BIN ARGS` directly (no `cli`, no wrap) |
| `wrun ARGS...` | run `[wrap] BIN ARGS` to completion (a second host, a failing start) |
| `rc N` / `rcnot N` | last exit code is / is not N |
| `has TEXT` / `lacks TEXT` | last output contains / does not contain TEXT (rest of line) |
| `poll MS TEXT` | re-run the last `cli`/`run`/`wrun` every 100 ms until its output has TEXT |
| `fast MS` | the last command finished within MS milliseconds |
| `write PATH TEXT` | create PATH holding TEXT |
| `exists PATH` / `absent PATH` | PATH exists / does not exist |
| `sleep MS` | pause |
| `stop` | `close-window`, then kill the host's process group |

Arguments split on blanks, `"..."` groups, escapes `\r \n \t \e \\ \" \s`.
`{ep}` expands to the control endpoint and `{dir}` to the scratch directory.
Every command runs under a 60 s deadline, so a hang fails the case.
Before trusting a new case, break its expectation once and watch it fail.

Rust host facts the cases depend on (0.2.26): on Linux `--headless` still needs a
display (CI wraps it in `xvfb-run`) and `new-tab`/`wait-text` refuse until
`attach-gui`; on Windows there is no detachable window (`attach-gui` refuses) and
`--cols/--rows` are ignored. The control replay cache holds 1024 requests for
10 minutes: a poller that sends more than that to one host locks it out, so keep
`poll` loops short and use one host per case.
