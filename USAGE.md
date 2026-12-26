# ngPost Usage Guide

ngPost is a tool that uploads (posts) files to Usenet. If you want, it compresses the
files with RAR and splits them into parts, adds a repair file (par2) next to them, then
sends those files to the Usenet server as articles and leaves you an **NZB** file. The
NZB is the "index card" of that post: downloader programs (like SABnzbd, NZBGet) read
this card and collect the files.

This version in this folder is a **Rust rewrite** of the original ngPost v4.16. The goal
is to do exactly the same job: the same commands, the same `ngPost.conf` settings, the
same output, the same exit codes. There is no interface (no GUI), command line only.

## Download (prebuilt exe)

If you do not want to build it yourself, grab the ready-made single-file executable:

- **Download:** [ngpost-rs.exe](https://github.com/hayalperestr/ngpost-rs/releases/latest/download/ngpost-rs.exe)
- **Version:** 4.16.0 (Windows x64)
- **Size:** about 1.1 MB
- **SHA-256:** `482497a00263e548ef946b68299bb0fe7566e5da3779953d1dfa54fcdbe0369d`

The exe is self-contained: 64-bit Windows 10 or newer is the only requirement, no DLLs
and no VC++ redistributable. Put it in any folder, open a terminal there and run
`ngpost-rs.exe --help`; the config file `ngPost.conf` is read from the folder you run
the command from (or pass one with `-c <path>`). External tools are needed only for
their features: `Rar.exe` for `--compress`, `par2.exe` for `--gen_par2`.

```powershell
.\ngpost-rs.exe -S "user:pass@@@news.yourserver.com:563:4:ssl" -g alt.binaries.test ^
  -i "C:\share\movie.mkv" -o "C:\nzb\movie.nzb"
```

The rest of this guide applies to the exe exactly as it does to a freshly built binary.

---

## 1. Building

Rust must be installed on the computer. Then, in this folder:

```powershell
cargo build --release --offline
```

Resulting program: `target\release\ngpost-rs.exe`. If you like, you can rename it to
`ngPost.exe` and use it (the help text prints the program's own name, so that is fine).

If a quick build is enough, `cargo build --offline` works too; the program is then
produced under `target\debug\ngpost-rs.exe`.

Two external tools are used:

| Tool | What for | Where from |
|---|---|---|
| RAR (or 7-Zip) | Compression, encryption, splitting | WinRAR installation (`Rar.exe`) |
| par2 (`par2.exe`) | Generating repair files | The `par2cmdline` folder shipped with ngPost |

You **must supply** the RAR path for compression (`RAR_PATH` or `--rar_path`); otherwise
you get `Error: you must provide the RAR path`. For par2, if you give no path, the
program first looks for `par2.exe` next to itself, then for `par2.exe` on PATH.

---

## 1b. Giving it to another computer

The program is a single file: you can copy `target\release\ngpost-rs.exe` and give it
to a friend; no DLLs need to be placed beside it. The C runtime is embedded in the exe
(thanks to the `crt-static` setting in `.cargo\config.toml`), so the other side does not
need "VC++ Redistributable" installed. The only requirement is **64-bit Windows 10 or
newer**.

What the other side needs:

| Case | Required |
|---|---|
| Plain post (no compression) | Just the exe |
| Compression / encryption / splitting | WinRAR must be installed (`Rar.exe`), path given via `RAR_PATH` |
| par2 repair file | `par2.exe`; either give the path via `PAR2_PATH` or put it next to the exe |
| Server info | An `ngPost.conf` file (their own server/password) or `-S` on the command line |

If `ngPost.conf` is missing the program still runs, but prints the warning "The default
config file doesn't exist" and continues with defaults; in that case you must give the
server info with `-S`. Tell your friend to prepare an `ngPost.conf` with their own
settings next to the exe (see sections 3 and 4).

Because the exe is unsigned, Windows may show the "Windows protected your PC" warning on
first run: *More info* -> *Run anyway*.

---

## 2. Shortest working example

You have a file and a server. One line:

```powershell
.\ngpost-rs.exe -S "user:pass@@@news.yourserver.com:563:4:ssl" ^
  -g alt.binaries.test -f me@example.com ^
  -i "C:\share\movie.mkv" -o "C:\nzb\movie.nzb"
```

Here:

- `-S` server info: `user:pass@@@host:port:connection_count:ssl`
  (write `nossl` to connect without encryption, port 119)
- `-g` which group (newsgroup) to post to, comma-separated, no spaces
- `-f` sender address (randomly generated if omitted)
- `-i` file or folder to upload (can be given multiple times)
- `-o` resulting NZB file (if omitted, the NZB lands in the `nzbPath` folder from the
  config, named after the first input; if `nzbPath` is not set either, in the folder you
  ran the command from)

When the program finishes, `C:\nzb\movie.nzb` is ready.

---

## 3. Config file: `ngPost.conf`

### Where is it looked for?

1. If you gave `-c <path>`: that file. If it cannot be read, the program errors and exits
   with **2**.
2. If not given: `ngPost.conf` **in the folder where you run the command**. If found, it
   prints `Using default config file: ngPost.conf`.
3. If that does not exist either, it prints the warning `The default config file doesn't
   exist:  "ngPost.conf"` and continues with **default values** - i.e. the config file
   is not mandatory.

> Note: the file is looked for in the folder of the command line, not next to the exe. If
> you run the exe from somewhere else, give the full path with `-c`.

### Format

- Each line is `KEY = value`. Keys are case-insensitive.
- Lines starting with `#` are comments.
- A `[SERVER]` line starts a new server block. Multiple `[SERVER]` blocks = multiple servers.
- Unknown keys are silently ignored.
- Case does not matter, but **the underscore does**: the correct spelling is `nzbPath`;
  `NZB_PATH` (with an underscore) is not recognized and is silently ignored without any
  warning. Likewise keys such as `TMP_DIR`, `RAR_PATH` have underscores, while keys such
  as `article_size`, `thread`, `msg_id` do not - use the table below verbatim.

### Example file

```ini
# ---- general ----
LANG            = EN
nzbPath         = C:\nzb
TMP_DIR         = C:\temp\ngpost
GROUPS          = alt.binaries.test,alt.binaries.misc
GROUP_POLICY    = ALL
FROM            = me@example.com
THREAD          = 4
ARTICLE_SIZE    = 716800
MSG_ID          = ngPost
RETRY           = 5
DISP_PROGRESS   = BAR
OBFUSCATE       = false
LOG_IN_FILE     = false
SOCK_TIMEOUT    = 30
RESUME_WAIT     = 30
NO_RESUME_AUTO  = false

# ---- compression / par2 ----
RAR_PATH        = C:\Program Files\WinRAR\Rar.exe
RAR_SIZE        = 0
RAR_MAX         = 99
RAR_NAME        =
RAR_PASS        =
RAR_EXTRA       =
KEEP_RAR        = false
RAR_NO_ROOT_FOLDER = false
LENGTH_NAME     = 17
LENGTH_PASS     = 13
PAR2_PCT        = 10
PAR2_PATH       = C:\ngPost\par2cmdline\par2.exe
PACK            = COMPRESS,GEN_NAME,GEN_PASS,GEN_PAR2

# ---- automatic mode ----
MONITOR_NZB_FOLDERS   = false
MONITOR_EXTENSIONS    =
MONITOR_IGNORE_DIR    = false
MONITOR_SEC_DELAY_SCAN = 1

# ---- after posting ----
POST_HISTORY    = C:\ngpost\history.csv
FIELD_SEPARATOR = ;
NZB_UPLOAD_URL  =

# ---- network ----
# PROXY_SOCKS5  = user:pass@127.0.0.1:1080

# ---- servers ----
[SERVER]
HOST        = news.yourserver.com
PORT        = 563
SSL         = true
USER        = user
PASS        = pass
CONNECTION  = 8
ENABLED     = true
NZBCHECK    = false
```

Do not write comments to the right of values; `#` is a comment only at the start of a line
(inline comments are not supported).

---

## 4. Config key reference

### General

| Key | Default | What it does |
|---|---|---|
| `LANG` | EN | Interface language. EN, FR, DE, ES, NL, PT, ZH. Unknown code -> English. |
| `nzbPath` | empty (= folder you ran the command from) | Folder where NZBs are written. If given and not writable, exit 2. |
| `GROUPS` | alt.binaries.test, alt.binaries.misc | Target groups, comma-separated. |
| `GROUP_POLICY` | ALL | ALL: all groups for every post. EACH_POST: first group for every post. EACH_FILE: first group for every file. |
| `FROM` | none (random) | Sender address. |
| `GEN_FROM` | false | New random address for every post (`--gen_from`). |
| `THREAD` | CPU count | Number of threads. |
| `ARTICLE_SIZE` | 716800 | Bytes per article. |
| `MSG_ID` | ngPost | The part after @ in the Message-ID. |
| `RETRY` | 5 | Retry count for a failed article. |
| `DISP_PROGRESS` | NONE | NONE / BAR / FILES. |
| `OBFUSCATE` | false | Hides subjects. Can be `true` or `article`. If you lose the NZB you cannot find the post. |
| `NZB_RM_ACCENTS` | false | Strips accents from file names inside the NZB. |
| `LOG_IN_FILE` | false | Also writes the log to a file. |
| `SOCK_TIMEOUT` | 30 | Socket timeout (seconds). |
| `RESUME_WAIT` | 30 | Wait after a dropped connection (seconds). |
| `NO_RESUME_AUTO` | false | If true, does not reconnect after a drop, gives up. |
| `PREPARE_PACKING` | false | Prepares compression ahead (sequential in this version). |

### Compression and par2

| Key | Default | What it does |
|---|---|---|
| `RAR_PATH` | none | Path to `Rar.exe`. If the path contains "7z", it is used as 7-Zip. |
| `RAR_EXTRA` | empty | Extra arguments passed to Rar. |
| `RAR_SIZE` | 0 | Part size in MB. 0 = no splitting. |
| `RAR_MAX` | 99 | Maximum number of parts (part size is enlarged if exceeded). |
| `RAR_NAME` / `RAR_PASS` | empty | Fixed archive name / password. |
| `LENGTH_NAME` / `LENGTH_PASS` | 17 / 13 | Random name / password length. |
| `KEEP_RAR` | false | Keeps the temporary archive after posting. |
| `RAR_NO_ROOT_FOLDER` | false | Does not put the root folder into the archive when compressing a folder. |
| `PAR2_PCT` | 0 | Repair percentage. 0 = no par2 generated. |
| `PAR2_PATH` | none | Path to `par2.exe`. If not given, `par2.exe` next to the exe, then PATH is searched. |
| `PAR2_ARGS` | empty | Ready-made arguments for par2 (instead of percentage). |
| `PACK` | empty | Key list used with `--pack`: COMPRESS, GEN_NAME, GEN_PASS, GEN_PAR2. |
| `TMP_DIR` | empty | Location for temporary files. |
| `TMP_RAM` | none | RAM disk folder. If it fits, temporary files are written there. |
| `TMP_RAM_RATIO` | 1.1 | Free space multiplier required for the RAM disk. Must be between 1.1 and 2.0. |

### Automatic mode and after posting

| Key | Default | What it does |
|---|---|---|
| `MONITOR_NZB_FOLDERS` | false | Also leaves the NZB inside the monitored folder. |
| `MONITOR_EXTENSIONS` | empty | Comma-separated extension list; new files with these extensions are ignored. |
| `MONITOR_IGNORE_DIR` | false | Ignores new folders while monitoring (files only). |
| `MONITOR_SEC_DELAY_SCAN` | 1 | Scan interval, seconds (1-120). |
| `POST_HISTORY` | none | Appends every post to a CSV. |
| `FIELD_SEPARATOR` | ; | CSV separator. |
| `NZB_UPLOAD_URL` | none | Uploads the NZB to an ftp/http/https address. |
| `NZB_POST_CMD` | none | Runs a shell command when the post finishes (can be given multiple times). |
| `SHUTDOWN_CMD` | none | Command to run when everything is done (e.g. shut down the machine). |
| `PROXY_SOCKS5` | none | Routes NNTP connections through a SOCKS5 proxy: `[user:pass@]host:port`. |

### `NZB_POST_CMD` placeholders

These are filled in before the command runs:

| Placeholder | Value |
|---|---|
| `__nzbPath__` | Full path of the NZB |
| `__nzbName__` | NZB name (without extension) |
| `__groups__` | Groups, comma-separated |
| `__rarName__` | Archive name (empty if none) |
| `__rarPass__` | Archive password (empty if none) |
| `__sizeInByte__` | Total bytes posted |
| `__nbFiles__` | File count |
| `__nbArticles__` | Article count |
| `__nbArticlesFailed__` | Failed article count |

Example: `NZB_POST_CMD = curl -T __nzbPath__ https://example.com/upload?pass=__rarPass__`

---

## 5. Command line options

To see the list: `ngpost-rs.exe --help`

### General

| Option | What it does |
|---|---|
| `--help` | Prints help and exits. |
| `-v`, `--version` | Prints version. |
| `-c`, `--conf <file>` | Config file. |
| `-d`, `--debug` | Verbose output. |
| `--fulldebug` | Even more verbose. |
| `-l`, `--lang <code>` | Language (EN/FR/DE/ES/NL/PT/ZH). |
| `-q`, `--quiet` | Quiet mode: suppresses the config line, debug details and progress display (post start/summary lines are still printed, errors go to stderr). |
| `--disp_progress NONE/BAR/FILES` | Progress display. |
| `--check <nzb>` | Asks the server whether the articles in the NZB exist (nzbCheck). |

### Input / output

| Option | What it does |
|---|---|
| `-i`, `--input <path>` | File or folder. Can be given multiple times. |
| `-o`, `--output <file>` | NZB path. If omitted, inside `nzbPath`, named after the first input. |
| `-x`, `--obfuscate` | Hides subjects. |
| `-g`, `--groups <list>` | Groups, comma-separated, no spaces. |
| `-m`, `--meta <data>` | Extra info in the header, e.g. `password=qwerty42`. Can be given multiple times. |
| `-f`, `--from <address>` | Sender. |
| `-a`, `--article_size <bytes>` | Article size. |
| `-z`, `--msg_id <suffix>` | Message-ID suffix. |
| `-r`, `--retry <count>` | Retry count. |
| `-t`, `--thread <count>` | Thread count. |
| `--gen_from` | Random address for every post. |

### Automatic mode

| Option | What it does |
|---|---|
| `--auto <folder>` | Scans the folder, posts **every file/folder as a separate post**. `--compress` (or `--gen_par2`) is required. Can be given multiple times. |
| `--monitor <folder>` | Watches the folder, posts each new file/folder separately. `--compress` is required (exception: `--gen_par2` + `MONITOR_IGNORE_DIR`). Ctrl+C to quit. |
| `--rm_posted` | Deletes the file/folder after posting. Only with `--auto`/`--monitor`. |
| `--pack` | Enables the keys in the `PACK` list. |

### Compression / par2

| Option | What it does |
|---|---|
| `--compress` | Compresses with RAR or 7z. |
| `--gen_par2` | Generates par2 (`PAR2_PCT` or `PAR2_ARGS` required). |
| `--rar_path <path>` | `Rar.exe` (or `7z.exe`). |
| `--rar_size <MB>` | Part size. |
| `--rar_max <count>` | Maximum parts. |
| `--rar_name <name>` | Fixed archive name. |
| `--rar_pass <password>` | Fixed password. |
| `--gen_name` | Random archive name. |
| `--gen_pass` | Random password. |
| `--length_name <n>` | Name length. |
| `--length_pass <n>` | Password length. |
| `--rar_no_root_folder` | Omits the root folder from the archive. |
| `--par2_pct <percent>` | Repair percentage. |
| `--par2_path <path>` | Path to `par2.exe`. |
| `--tmp_dir <folder>` | Temporary folder. |

### Server

| Option | What it does |
|---|---|
| `-S`, `--server <spec>` | Server on one line: `(user:pass@@@)?host:port:connections:(no)?ssl`. Can be given multiple times. |
| `-h`, `--host <host>` | Server name. **`-P`, `-s`, `-u`, `-p`, `-n` are only considered when `-h` is given.** |
| `-P`, `--port <port>` | Port (default 563 for SSL, 119 otherwise). |
| `-s`, `--ssl` | Use SSL. |
| `-u`, `--user <user>` | Username. |
| `-p`, `--pass <password>` | Password. |
| `-n`, `--connection <count>` | Connection count. |

If `-S` / `-h` is given, servers in the config are **ignored**. If neither is given, the
`[SERVER]` blocks in the config are used.

---

## 6. Recipes

### a) Plain post (no compression)

```powershell
.\ngpost-rs.exe -S "user:pass@@@news.yourserver.com:563:6:ssl" -g alt.binaries.test ^
  -i "C:\share\file1.mkv" -i "C:\share\file2.mkv" -o "C:\nzb\pair.nzb"
```

Two files go in a single NZB as a single post. If you give a folder with `-i`, **the files
inside it** go (only that folder's own files, not subfolders).

### b) Encrypt + hide name + par2

```powershell
.\ngpost-rs.exe -S "user:pass@@@news.yourserver.com:563:4:ssl" -g alt.binaries.test ^
  --compress --gen_name --gen_pass --gen_par2 --par2_pct 10 ^
  --rar_path "C:\Program Files\WinRAR\Rar.exe" --rar_size 500 ^
  -i "C:\share\movie" -o "C:\nzb\movie.nzb"
```

Result: an archive with a random name, a random password, split into 500 MB parts, plus
10% par2. The file/password also appears in `POST_HISTORY` and `NZB_POST_CMD` placeholders.

Because the archive name and password are randomly generated, **write them down**.

### c) `--auto`: post everything in a folder separately

```powershell
.\ngpost-rs.exe --auto "C:\share\incoming" --pack --rm_posted --disp_progress FILES
```

Here `--pack` activates the `PACK = COMPRESS,GEN_NAME,GEN_PASS,GEN_PAR2` line from the
config. `--rm_posted` deletes what was posted. `FILES` prints one line per file.

If the folder has 10 files, 10 separate NZBs and 10 separate posts are created.

### d) `--monitor`: watch the folder, post what arrives

```powershell
.\ngpost-rs.exe --monitor "C:\share\inbox" --pack --rm_posted --disp_progress FILES
```

The program stays open and automatically posts every new file/folder that lands in the
folder. Ctrl+C to stop.

- `MONITOR_EXTENSIONS = .part,.tmp` -> files with these extensions are ignored (half-
  downloaded files).
- `MONITOR_IGNORE_DIR = true` -> new folders are ignored, only files are posted.
- `MONITOR_NZB_FOLDERS = true` -> the NZB is also left in the monitored folder.

### e) `--check`: is the post really there?

```powershell
.\ngpost-rs.exe --check "C:\nzb\movie.nzb"
```

Asks the server about the articles in the NZB. Which server is used: the `[SERVER]` block
with `NZBCHECK = true` in the config. If there is no such server, the program falls back to
the first server in the config (the original hangs in this case - see the differences
section).

### f) Use a RAM disk

```ini
TMP_RAM = R:\ngpost
TMP_RAM_RATIO = 1.2
```

Compression/par2 temporary files are written to the RAM disk if there is enough space
(`Using TMP_RAM path as temporary folder. Post size: ...`). If there is not enough space it
warns and falls back to `TMP_DIR`.

### g) Behind a SOCKS5 proxy

```ini
PROXY_SOCKS5 = user:pass@127.0.0.1:1080
```

In this version the NNTP connection **really** goes through the proxy.

### h) Run something when finished

```ini
NZB_POST_CMD = curl -s -T __nzbPath__ https://example.com/upload
SHUTDOWN_CMD = shutdown /s /t 60
```

---

## 7. Exit codes

| Code | Meaning |
|---|---|
| 0 | Success. |
| 1 | Runtime error. Most often: no NNTP server at all (`Error: there are no NntpConnection...`). Also when the config file cannot be read/processed. |
| 2 | Config error: `TMP_RAM` is not a folder/not writable, `TMP_RAM_RATIO` outside 1.1-2.0, `nzbPath` not writable, `PROXY_SOCKS5` malformed, `NZB_UPLOAD_URL` unsupported protocol, `-c` file unreadable. |
| 3 | Unknown option (`Error syntax: Unknown option '...'`). |
| 4 | Options given but no input (`-i`, `--auto`, `--monitor` none present). Run with no arguments at all prints help and exits 0. |
| 5 | `--rm_posted` (`--del`) used without `--auto`/`--monitor`. |
| 6 | `--auto` without compression/par2. |
| 7 | `--auto` argument is not a folder. |
| 8 | `--monitor` without compression (and no `MONITOR_IGNORE_DIR`). |
| 9 | `--monitor` argument is not a folder. |
| 10 | `-t` is not an integer. |
| 11 | `-a` is not an integer. |
| 12 | `-r` is not an integer. |
| 13 | par2 requested but `PAR2_PCT` is 0 and `PAR2_ARGS` is empty. |
| 14 | `-S` format is malformed. |
| 15 | `-P` is not an integer (only with `-h`). |
| 16 | `-n` is not an integer (only with `-h`). |
| 17 | Input cannot be read, or in non-compressed mode the folder has no files. |

Checks run in the order above; if there are several errors you get the code of the **first**
one that matches (e.g. if `--monitor` is both not a folder and there is no compression you
get 8; add `--compress` and you get 9).

---

## 8. Reading the output

### Plain post

```
Using default config file: ngPost.conf


[11:01:25.014] Start posting: big.nzb
[11:01:25.014] Number of available Nntp Connections: 2

[11:01:25.014] Upload size: 4.88 kB in 00:00:00.010 (0 sec)                  => average speed: 452.48 kB/s (2 connections on 4 threads)
[11:01:25.014] nzb file: C:/nzb/big.nzb
```

Line by line:

| Line | Meaning |
|---|---|
| `Start posting: big.nzb` | NZB name of this post. |
| `Number of available Nntp Connections: 2` | Total connections opened. |
| `Upload size: 4.88 kB in 00:00:00.010 (0 sec)` | Bytes posted, duration. |
| `=> average speed: 452.48 kB/s (2 connections on 4 threads)` | Average speed, connection and thread count. |
| `nzb file: ...` | The written NZB. |

### Compressed post

With compression an archive line appears in between:

```
[11:01:49.553] Start posting: a.nzb
[11:01:49.553] Compressing files: Rar.exe a -ep1 -m0 -idp -v42m tmp/a/a.rar C:/share/in/a.txt

********

[11:01:49.611] Number of available Nntp Connections: 2

[11:01:49.629] Upload size: 1.24 kB in 00:00:00.014 (0 sec)                  => average speed:  84.09 kB/s (2 connections on 4 threads)
[11:01:49.629] nzb file: a.nzb
[11:01:49.629] file: a.nzb, rar name: a
```

The `********` lines indicate Rar is working (each star is an output chunk). If the archive
has a password, the last line becomes `file: a.nzb, rar name: a, rar pass: <password>`.

### Progress displays

`--disp_progress BAR` - a single line, overwrites itself:

```
[==================================================] 100 % (1 / 1) avg. speed: 479.98 kB/s
```

The value in parentheses is the **article count** (not bytes).

`--disp_progress FILES` - one line when each file finishes:

```
[11:02:53.037][avg. speed: 521.06 kB/s] <<<<< [1/1] a.bin
```

`[1/1]` = which file / total files.

### `-d` (debug)

Extra detail lines are added: which file is being compressed, which temporary folder was
used, the message-id of each article, etc. `--fulldebug` prints even more.

### `--auto` / `--monitor`

Each post is printed separately with the same blocks. At the start the monitored folder is
announced:

```
===> Auto dir: C:/share/incoming
```

---

## 9. Troubleshooting

| Symptom | Cause / solution |
|---|---|
| `Error: there are no NntpConnection...` | No server spec. Add `-S`, `-h` or a `[SERVER]` in the config. |
| `Error Socket: Connection refused` + `we lost all the connections...` | Server address/port wrong or server down. Check 563/SSL vs 119/plain port match. |
| `the nzbPath '...' is not writable...` (exit 2) | `nzbPath` folder missing or no write permission. |
| `TMP_RAM should be a directory!...` | `TMP_RAM` points to a non-existent path. |
| `Couldn't use TMP_RAM as there is not enough space...` | RAM disk full; lower `TMP_RAM_RATIO` or enlarge the RAM disk. The program falls back to `TMP_DIR`. |
| `The temporary directory '...' already exists...` | An old temp folder with the same archive name is left over. Delete it, or use `--gen_name`. |
| `Error: you must provide the RAR path...` | `--compress` present but no `RAR_PATH`/`--rar_path`. |
| `can't generate par2 if the redundancy percentage is null` (exit 13) | `--gen_par2` present, `PAR2_PCT` 0. Give a percentage or set `PAR2_ARGS`. |
| `--auto only works with --compress or --gen_par2...` (exit 6) | `--auto` needs compression or par2. If using `--pack`, `PACK` must contain COMPRESS/GEN_PAR2. |
| `--monitor only works with --compress...` (exit 8) | `--monitor` needs `--compress`. Exception: `--gen_par2` + `MONITOR_IGNORE_DIR = true`. |
| `the input folder '...' has no files...` (exit 17) | In non-compressed mode the folder has no files of its own (subfolders don't count). Add `--compress` or give the right folder. |
| Turkish characters garbled | Output is written with the Windows system code page (the original's behaviour). Make the console code page match the system: `chcp 1254` on this machine. |
| `No file or folder found to post` (exit 1) | No files to post in the `--auto`/`--monitor` folder. |
| `--check` gives no result | A `[SERVER]` block with `NZBCHECK = true` is required. |

---

## 10. Known differences from the original

This version deliberately differs in these points:

- **No GUI.** Run with no arguments the original opens its window; this version prints the
  help and exits.
- **No startup version check** (the original checks GitHub for a new version).
- **`PROXY_SOCKS5` really works.** In the original this setting only proxies its own version
  check; the NNTP connection still goes out directly.
- **`-d` output** is not byte identical (extra lines/ordering may differ).
- **`--check`** falls back to the first server when there is no `NZBCHECK` server (the
  original hangs).
- **`PREPARE_PACKING`** runs sequentially (the original prepares in parallel).
- **Multi-file `FILES` display**: the original may print the stats block again between
  lines when one connection finishes its work early; this version prints each `<<<<<` line
  as its file finishes, and the summary once at the end.

Apart from these, the command line, config file, output and exit codes match the original.

---

## 11. Developer note: verification

This port is verified by **comparing real output** against the original v4.16. The test
harness lives outside this repository, under `C:\ngPost\e2e`:

| File | What it does |
|---|---|
| `run-all.cjs` | End-to-end cases (plain post, compression, par2, `--auto`, `--monitor`, BAR/FILES). |
| `cli.cjs cli-cases.json` | Exit codes and syntax errors. |
| `clihelp.cjs` | Help text and argument parsing (byte for byte). |
| `ram.cjs` | `TMP_RAM` behaviour. |
| `check.cjs` | `--check`. |
| `dead.cjs` | Unreachable server behaviour. |

All tests run against recording mock NNTP servers; they do not post to real Usenet.

Unit tests on the Rust side:

```powershell
cargo test --offline
```

---

## Quick reference card

```text
Server       -S "user:pass@@@host:port:connections:ssl"   (or config [SERVER])
Input        -i <file|folder>      Output   -o <nzb>
Groups       -g alt.binaries.x,y
Compress    --compress --gen_name --gen_pass --gen_par2 --par2_pct 10
Automatic   --auto <folder> | --monitor <folder> [--pack] [--rm_posted]
Progress    --disp_progress NONE|BAR|FILES   -d verbose   -q quiet
Config      -c <file>   (otherwise ./ngPost.conf)
```