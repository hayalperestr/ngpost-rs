// Minimal recording NNTP server: logs commands and stores posted articles.
// Usage: node mock-nntp.mjs <outDir> [port]
import net from 'node:net';
import fs from 'node:fs';
import path from 'node:path';

const outDir = process.argv[2] ?? 'capture';
const port = Number(process.argv[3] ?? 1119);
fs.mkdirSync(outDir, { recursive: true });
const log = fs.createWriteStream(path.join(outDir, 'commands.log'), { flags: 'a' });
const artDir = path.join(outDir, 'articles');
fs.mkdirSync(artDir, { recursive: true });

// Optional delay before acknowledging a posted article, so progress output can
// be sampled mid-post (MOCK_DELAY_MS=300).
const delayMs = Number(process.env.MOCK_DELAY_MS || 0);
let n = 0; // global counter: two connections must not overwrite each other
net.createServer((sock) => {
  let buf = Buffer.alloc(0);
  let posting = false;
  sock.write('200 mock ready\r\n');
  sock.on('data', (chunk) => {
    buf = Buffer.concat([buf, chunk]);
    for (;;) {
      const idx = buf.indexOf('\r\n');
      if (idx < 0) break;
      if (!posting) {
        const line = buf.subarray(0, idx).toString('latin1');
        buf = buf.subarray(idx + 2);
        log.write(`CMD ${new Date().toISOString()} ${line}\n`);
        const cmd = line.split(' ')[0].toUpperCase();
        if (cmd === 'CAPABILITIES') sock.write('101 Capability list:\r\nVERSION 2\r\nPOST\r\n.\r\n');
        else if (cmd === 'MODE') sock.write('200 reader mode\r\n');
        else if (cmd === 'AUTHINFO') {
          const sub = line.split(' ')[1]?.toUpperCase();
          if (sub === 'USER') sock.write('381 password required\r\n');
          else sock.write('281 auth ok\r\n');
        } else if (cmd === 'POST') {
          posting = true;
          sock.write('340 send article\r\n');
        } else if (cmd === 'GROUP') sock.write('211 1 1 1\r\n');
        else if (cmd === 'STAT') {
          // ids containing "missing" report 430 so a check case has a hole
          const id = line.slice(5).trim();
          if (id.includes('missing')) sock.write('430 no such article\r\n');
          else sock.write('223 0 ' + id + '\r\n');
        }
        else if (cmd === 'QUIT') {
          sock.write('205 bye\r\n');
          sock.end();
        } else sock.write('200 ok\r\n');
      } else {
        // look for the terminating "\r\n.\r\n"
        const end = buf.indexOf('\r\n.\r\n');
        if (end < 0) break;
        const art = buf.subarray(0, end + 2); // keep trailing CRLF
        buf = buf.subarray(end + 5);
        n++;
        fs.writeFileSync(path.join(artDir, `art-${String(n).padStart(3, '0')}.bin`), art);
        const reply = () => {
          sock.write('240 Article received\r\n');
          posting = false;
        };
        if (delayMs > 0) setTimeout(reply, delayMs); else reply();
      }
    }
  });
  sock.on('error', () => {});
}).listen(port, '127.0.0.1', () => console.error(`mock nntp on 127.0.0.1:${port}`));