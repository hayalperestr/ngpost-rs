# ngPost v4.16 — behaviour captured by black-box observation

Everything here was measured by running `C:\ngPost\v4.16_x64\ngPost.exe` against
local mock servers (no source was read). Treat it as the specification for the
Rust port.

Test environment used for the captures:

- config `C:\ngPost\cap\ngPost.conf` (ASCII path, required on this machine)
- mock NNTP: `node tools/mock-nntp.mjs <outDir> <port>`
- mock NNTP with STAT: `C:\ngPost\cap\mock-check.mjs <outDir> <port> [presentIdsFile]`
- flaky NNTP: `C:\ngPost\cap\mock-flaky.mjs <outDir> <port> <okArticles>`
- HTTP logger: `node C:\ngPost\shim\http-log.mjs <outDir> <port>`
- raw TCP logger: `node C:\ngPost\cap\raw-log.mjs <outFile> <port>`
- argv shim (logs argv, exit 0): `C:\ngPost\shim\bin\{rar,7z,par2,postcmd,nzbCheck}.exe`
  logs to `%SHIM_LOG%` as `<ms>\t<cwd>\t<exe>\t<arg>...`
- `C:\ngPost\shim\bin\7z-real.exe` is a real 7-Zip 26.06

## 1. Compression: rar

Single file (`-i file`, `--compress`):

```
Rar.exe a -ep1 -m0 -idp <TMP>/<name>.rar <input>
```

Folder (`-i folder`, `--compress`), archive named after the post:

```
Rar.exe a -ep1 -m0 -idp [-hp<pass>] <TMP>/<base>/<base>.rar <folder> -r
```

- default extra is `-ep1 -m0`; `-idp` is appended by ngPost
- `-hp<pass>` (header encryption) goes right before the archive path
- `-r` is appended only for folders
- archive directory is `TMP/<base>/`, archive file `<base>.rar`
- with `--gen_name` `<base>` is 17 random alphanumerics (LENGTH_NAME)
- with `--gen_pass` the password is 13 random alphanumerics (LENGTH_PASS)
- debug line: `[HH:MM:SS.mmm] Compressing files: <full command line>`
- after the tool: `=> rar exit code: 0`
- on success the temporary folder is deleted: `External process deleted.`

## 2. Compression: 7z

ngPost picks 7-Zip when the configured `RAR_PATH` file name contains `7z`
(output extension `.7z`). Captured:

```
7z.exe a -mx0 -mhe=on <TMP>/<base>/<base>.7z <folder> -r
7z.exe a -mx0 -mhe=on -pw<pass> <TMP>/<base>/<base>.7z <folder> -r
```

- no `-ep1`, no `-idp` for 7z
- default extra `-mx0 -mhe=on` (RAR_EXTRA overrides it)
- password flag is `-pw<pass>` (not `-hp`)
- `-r` for folders

## 3. par2

Only generated with `--gen_par2` (or `--auto_compress`); `PAR2_PCT` is the
redundancy percentage. Captured:

```
par2.exe c -l -m1024 -r8 <TMP>/<base>/<base>.par2 <TMP>/<base>/<base>*rar -q
```

- `-r<pct>` carries the percentage
- the input is the glob `<base>*rar` (volumes included), `-q` last
- output `.par2` lives next to the archive in `TMP/<base>/`
- debug line: `[HH:MM:SS.mmm] Generating par2: <cmd>` then `=> par2 exit code: 0`

## 4. NZB_POST_CMD placeholders

Command template from the config, substituted then run through the shell.
Observed argv for

```
postcmd.exe "__nzbPath__" "__nzbName__" "__groups__" __rarName__ __rarPass__ __sizeInByte__ __nbFiles__ __nbArticles__ __nbArticlesFailed__
```

with a 5000-byte file compressed to 5502 bytes:

```
"C:\ngPost\cap\out\c3.nzb" "c3" "alt.binaries.test" iAjZPePGkX5jlro8M AjS5yUncT2Cbd 5502 1 6 0
```

- `__nzbPath__` full path of the NZB
- `__nzbName__` NZB file name **without** the `.nzb` extension
- `__groups__` groups joined with `,`
- `__rarName__` archive base name (equals the NZB base name when nothing was compressed)
- `__rarPass__` archive password (empty when none)
- `__sizeInByte__` bytes actually posted (archive size, not source size)
- `__nbFiles__`, `__nbArticles__`, `__nbArticlesFailed__` counters
- printed after the run: `NZB Post cmd: <substituted command> exitcode: <code>`

## 5. History CSV

Header written on first use:

```
date;nzb name;size;avg. speed;archive name;archive pass;groups;from
```

Row:

```
2026/11/20 09:37:25;c3.nzb;5.37 kB;101.38 kB/s;iAjZPePGkX5jlro8M;AjS5yUncT2Cbd;alt.binaries.test;tester@example.com
```

- date `%Y/%m/%d %H:%M:%S`
- size and speed use a 1024 divisor with 2 decimals and unit `B`, `kB`, `MB`,
  `GB` (`3.00 B`, `5.37 kB`, `101.38 kB/s`)
- the speed written here differs from the one printed on stdout
  (stdout: `233.61 kB/s`, history: `101.38 kB/s`) — history uses
  posted bytes / total elapsed time

## 6. `--check`

`--check` takes a value (the NZB path); it is a standalone mode, no posting:

```
ngPost.exe --check <file.nzb>
```

Missing value error (exit code 3):

```
Error syntax: Missing value after '--check'.
To list the available options use: ngPost --help
```

Output, 4 articles all present (exit 0):

```
single.nzb has 4 articles
Nb Missing Article(s): 0/4 (check done in 00:00:00.012 (0 sec) using 1 connections on 1 server(s))
```

Output with one article missing (exit 1):

```
single.nzb has 4 articles
+ Missing Article on server: <065940b47b5a42dfad34a70f8483eb10@ngPost>
Nb Missing Article(s): 1/4 (check done in 00:00:00.011 (0 sec) using 1 connections on 1 server(s))
```

With `-d`, extra lines:

```
The file '[1/2] - "fileA.dat" yEnc (1/2) 5000' has 2 articles in the nzb (expected: 0)
The file '[2/2] - "fileB.bin" yEnc (1/1) 1000' has 1 articles in the nzb (expected: 0)
two.nzb has 3 articles
Using 1 Connections
[Con #1] Connected
[Con #1] Checking article <71cf2795d2cb4d6db96b693f749525c7@ngPost>
[Con #1] No more Article
Nb Missing Article(s): 0/3 (check done in 00:00:00.012 (0 sec) using 1 connections on 1 server(s))
```

Wire protocol: one `stat <message-id>` per article (lowercase, angle brackets),
`223` = present, `430` = missing. Connections are distributed over the servers
with `nzbCheck = true`.

## 7. Resume after network loss

Mock accepted 2 articles then closed every connection. Stdout:

```
[09:46:28.123] Start posting: r.nzb
[09:46:28.123] Number of available Nntp Connections: 1
[Poster #0 {NntpCon #1}] Closing connection...
[Poster #0 {NntpCon #1}] releasing Article: [1/1] fileA.bin - Article #3/5 <id: a682b51cf8b1485186f21ea2781ce021, nbTrySend: 0>
Sleep for 30 sec before trying to reconnect
Pause posting...
```

Stderr:

```
[Poster #0 {NntpCon #1}] Error Socket: The remote host closed the connection
[Poster #0 {NntpCon #1}] Connection lost, trying to reconnect! (nb disconnected: 1)
give up on Article: [1/1] fileA.bin - Article #3/5 <id: a682b51cf8b1485186f21ea2781ce021, nbTrySend: 0>
[Poster #0 {NntpCon #1}] Closing connection, Failed Article: ...
Error: disconnected connection: #1

we lost all the connections...
```

The process stays alive and retries after `RESUME_WAIT` seconds (minimum 30)
until the network is back. `NO_RESUME_AUTO = true` stops the post instead.

## 8. NZB upload (NZB_UPLOAD_URL)

Scheme validation happens before posting. `NZB_UPLOAD_URL =` (empty) gives:

```
Unsupported protocol for NZB_UPLOAD_URL (). You can only use: ftp, http, https
```

Supported schemes: `ftp`, `http`, `https` (no ftps/sftp). Raw bytes captured on
port 8099:

```
POST /upload HTTP/1.1
Host: 127.0.0.1:8099
User-Agent: ngPost C++ app
Content-Type: multipart/form-data; boundary="boundary_.oOo._XdNDUbqMqlYjy0gE+qnE8Ry0g1CQPB3L"
MIME-Version: 1.0
Content-Length: 1027
Connection: Keep-Alive
Accept-Encoding: gzip, deflate
Accept-Language: tr-TR,en,*
```

The body is multipart/form-data carrying the NZB (capture the exact field name
and file name by running the original against a logging server that answers).

## 9. Debug output

- `-d`: first line `Extra logs are ON`
- `--fulldebug`: `Extra logs are ON` then `Full debug logs are ON`
- `-d` posting trace:

```
+ File to compress: <name>
+ Adding folder to Compress: <path>
[09:37:25.649] Start posting: c3.nzb
[09:37:25.859] Number of available Nntp Connections: 1
PostingJob::_prepareArticles
[Builder #0] starting processing file <path>
[Builder #0] we've read 1024 bytes from 0 (=> new pos: 1024)
[Poster #0 {NntpCon #1}][Poster::getNextArticle] _articles.size() = 3
[Poster #0 {NntpCon #1}] start sending article: [1/1] <name> - Article #1/6 <id: <uuid>, nbTrySend: 0>
[Builder #0] finished processing file <path>
[Poster #0 {NntpCon #1}] No more articles
[Poster #0 {NntpCon #1}] Closing connection...
Finishing posting...
[09:37:25.879] Upload size: 5.37 kB in 00:00:00.023 (0 sec)                  => average speed: 233.61 kB/s (1 connections on 2 threads)
[09:37:25.879] nzb file: C:/ngPost/cap/out\c3.nzb
[09:37:25.879] file: c3.nzb, rar name: iAjZPePGkX5jlro8M, rar pass: AjS5yUncT2Cbd
NZB Post cmd: <cmd> exitcode: 0
All posters stopped...
=> closing application
```

Without `-d` the posting run prints only the banner/config line and the
`Upload size: ... => average speed: ...` / `nzb file:` lines.

## 10. Language

`-l FR` prints `Lang: fr` before the banner and translates the help text and the
error messages. Captured French help lives in `C:\ngPost\cap\fr-help.log`;
French syntax error:

```
Erreur de syntaxe: il faut au moins un fichier ou dossier d'entrée avec une des options -i, --auto ou --monitor
```

Without a config file:

```
The default config file doesn't exist:  "ngPost.conf"
```

Supported languages: EN, FR, ES, DE, NL, PT, ZH.

## 11. Article body (yEnc)

- header: `=ybegin part=P total=T line=128 size=FILE name=NAME`, `=ypart begin=BEGIN+1 end=BEGIN+LEN`
- payload: byte+42; escape as `=` + (value+64) for encoded 0x00, 0x0A, 0x0D, 0x3D
- a space (encoded 0x20) that opens a line is escaped too, as `=` + 0x60 (`=` + backtick):
  observed with 0xF6 at offsets 0/128/256/384 of a 512-byte file
- the break happens after an encoded unit reaches 128 chars, so an escape pair can end a line at 129
- footer: `=yend size=LEN pcrc32=<lowercase hex, no zero padding>`

## Environment notes

- The original crashes with `0xc0000094` (divide by zero) when the config
  contains `RAR_MAX = 0` or `RAR_SIZE = 0`; leave those keys out.
- Use ASCII paths only when testing the original.
