# ngpost-rs

A clean-room Rust reimplementation of the **ngPost v4.16** command line (CLI only,
no HMI). Same arguments, same `ngPost.conf` keys, same console output, same NZB
and article bytes.

Original project: <https://github.com/mbruel/ngPost>

- Usage guide (English): [USAGE.md](USAGE.md)
- Kullanım kılavuzu (Türkçe): [KULLANIM.md](KULLANIM.md)

## Download

Prebuilt 64-bit Windows binary (single file, no VC++ redistributable needed):
[ngpost-rs.exe](https://github.com/hayalperestr/ngpost-rs/releases/latest/download/ngpost-rs.exe)

## Build

```powershell
cargo build --release --offline
```

Binary: `target/release/ngpost-rs.exe`. Only two crates are used (`rand`,
`native-tls`), so the offline build needs no vendored sources beyond the local
cargo cache.

The exe is self-contained: `.cargo/config.toml` sets `-C target-feature=+crt-static`,
so the C runtime is linked in and the only imports left are OS libraries
(kernel32, ws2_32, secur32, crypt32, bcrypt, advapi32, ntdll). It runs on a machine
with nothing but 64-bit Windows 10+ - no VC++ redistributable, no DLLs beside it.
External tools are needed only for their features: `Rar.exe` (or 7-Zip) for
`--compress`, `par2.exe` for `--gen_par2`.

## Using the prebuilt exe

Put `ngpost-rs.exe` in any folder and open a terminal there. No installation, no DLLs,
64-bit Windows 10 or newer. `ngPost.conf` is read from the folder you run the command
from (or pass `-c <path>`); without it the program warns and uses defaults, so give the
server with `-S`.

```powershell
# help / version
.\ngpost-rs.exe --help
.\ngpost-rs.exe --version

# plain post: one file to one NZB
.\ngpost-rs.exe -S "user:pass@@@news.yourserver.com:563:4:ssl" ^
  -g alt.binaries.test -f me@example.com ^
  -i "C:\share\movie.mkv" -o "C:\nzb\movie.nzb"

# folder, compressed, random name + password, 10% par2, 500 MB parts
.\ngpost-rs.exe -S "user:pass@@@news.yourserver.com:563:4:ssl" -g alt.binaries.test ^
  --compress --gen_name --gen_pass --gen_par2 --par2_pct 10 ^
  --rar_path "C:\Program Files\WinRAR\Rar.exe" --rar_size 500 ^
  -i "C:\share\movie" -o "C:\nzb\movie.nzb"

# automatic: post each file in a folder separately, using PACK from the config
.\ngpost-rs.exe --auto "C:\share\incoming" --pack --rm_posted --disp_progress FILES

# monitor a folder and post whatever arrives (Ctrl+C to stop)
.\ngpost-rs.exe --monitor "C:\share\inbox" --pack --rm_posted --disp_progress FILES

# check that the articles of an NZB still exist on the server
.\ngpost-rs.exe --check "C:\nzb\movie.nzb"
```

Server spec: `-S user:pass@@@host:port:connections:ssl` (or `nossl` for port 119),
comma-separated groups with `-g`, repeatable `-i`. Multiple servers can be given with
repeated `-S`, or configured as `[SERVER]` blocks in `ngPost.conf`. `--compress` needs
`Rar.exe` (or 7-Zip), `--gen_par2` needs `par2.exe`.

`ngPost.conf` in the working directory is read exactly like the original
(`nzbPath`, `TMP_DIR`, `TMP_RAM`, `TMP_RAM_RATIO`, `RAR_PATH`, `RAR_SIZE`, `RAR_MAX`,
`RAR_PASS`, `PAR2_PATH`, `PAR2_PCT`, `PAR2_ARGS`, `PACK`, `META`, `PROXY_SOCKS5`,
`MONITOR_*`, `article_size`, `LENGTH_NAME`, `LENGTH_PASS`, ...). `--help` lists every
CLI flag; the full reference, recipes, exit codes and troubleshooting are in
[USAGE.md](USAGE.md) (English) and [KULLANIM.md](KULLANIM.md) (Türkçe).

## Parity

Verified against the original `ngPost.exe` (v4.16 x64) by running both binaries
against a recording mock NNTP server and a recording SOCKS5 proxy, then comparing
exit code, stdout, stderr, produced NZB files, the articles on the wire and the
proxy session log byte for byte (timestamps, speeds, message ids and random names
masked).

Covered and identical: plain post, duplicate-name rename, missing output folder, no
`-o` (NZB named after the first input, in `nzbPath` or the current folder), `--pack`
with RAR, 7z and par2, par2 only, `--auto`, `--monitor` with and without
`MONITOR_NZB_FOLDERS`, `TMP_RAM`, SOCKS5 with and without credentials, `--check`
(including `-q` and `-d`), the validation error paths with exit codes 2, 3, 5, 6, 7,
8, 9, 10, 11, 12, 13, 14, 15, 16 and 17, the TMP_RAM/TMP_RAM_RATIO config errors,
`--disp_progress BAR` (the 500 ms timer-driven bar with its average speed) and
`--disp_progress FILES` (the per-file `[ts][avg. speed: ..] <<<<< [i/n] name` line,
plus the `>>>>>` line in `-d`), and an unreachable server (`Error Socket: Connection
refused`, `Error: disconnected connection`, `we lost all the connections...`, then
the pause and the endless retry loop).

The comparison harness is a separate tool and is not part of this repository: it
runs both binaries against recorded mocks and covers e2e cases, CLI exit codes,
29 argument/help cases, `TMP_RAM`, `--check`, NZB output folder, SOCKS5 and
unreachable-server behaviour. Its normalizations are timing only: per-case output
folders are cleared first, NZB `<file>` blocks are sorted after detaching the
closing `</nzb>` (whichever file finishes last owns that tag), stdout is sorted for
one case whose stats block the original prints from several unguarded sites, and
Qt's occasional `QObject::killTimer: Timers cannot be stopped from another thread`
warning is dropped (the port has no Qt to emit it).

## Deliberate divergences

* **No HMI.** Started with no argument the original opens its GUI and never
  returns; this binary prints the banner and the help and exits 0. That single
  case is the only difference left in the argument/help comparison (28 of 29 are
  identical).
* **No version check on startup.** The original asks GitHub for `ngPost.pri`
  before parsing arguments and offers an upgrade. That phone-home is not ported.
* **`PROXY_SOCKS5` really proxies NNTP.** The original installs a `QNetworkProxy`
  that only its version check ever uses, so its NNTP socket goes out unproxied.
  The port tunnels the NNTP connection through the proxy, which is what the option
  promises.
* **`-d` debug mode is not byte identical.** The post, NZB and articles are, but
  the original's poster/thread lifecycle chatter ("threads quit", "All posters
  stopped...", "Destructing connection.."), its racy duplicate stats block and
  Qt's console re-encoding of external tool output (unmappable bytes become `?`,
  `\n` becomes `\r\n`) are only approximately reproduced. The two `-d` scenarios
  are marked `knownDivergent` in the harness.
* **`--check` without an `NZBCHECK` server** falls back to the enabled servers;
  the original creates zero connections and hangs.
* **`PREPARE_PACKING` is sequential.** The original overlaps the next queued job's
  compression with the current upload; this port posts one job at a time. Produced
  files and console output are identical, only the timing differs.
* **Multi-file `--disp_progress FILES` ordering.** When one connection runs out of
  files before the others, the original calls its finish routine again and prints a
  second, partial stats block in the middle of the per-file lines; where that block
  lands depends on thread timing. The port prints every `<<<<<` line as its file
  completes and the stats block once at the end.

## Layout

| file | role |
| --- | --- |
| `src/main.rs` | argument/config validation in the original's order, posting flow, `--auto`/`--monitor` |
| `src/cli.rs` | argument parsing (deferred numeric/server validation) |
| `src/conf.rs` | `ngPost.conf` reader |
| `src/post.rs` | article planning (sizes, message ids, subjects) |
| `src/poster.rs` | connections, retries, upload, NZB writing |
| `src/nntp.rs` | NNTP protocol and SOCKS5 tunnelling |
| `src/yenc.rs` | yEnc encoder (128-column, line-start escapes) |
| `src/nzb.rs` | NZB XML writer |
| `src/tools.rs` | RAR/7z/par2 invocation, folder scanning, monitor state |
| `src/check.rs` | `--check` (STAT over NZBCHECK servers) |
| `src/upload.rs` | NZB upload (transfer.sh/ftp/...) |
| `src/lang.rs` | translated help/error strings |

## License

MIT - see [LICENSE](LICENSE).