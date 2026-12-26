# ngPost Kullanım Kılavuzu

English usage guide: [USAGE.md](USAGE.md)

ngPost, Usenet'e dosya yükleyen (post eden) bir araçtır. Yüklediği dosyaları istersen RAR ile
şifreleyip parçalara böler, yanına onarım dosyası (par2) koyar, sonra da o dosyaları Usenet
sunucusuna article article gönderip elinde bir **NZB** dosyası bırakır. NZB, o gönderinin
"indeks kartı"dır: indirici programlar (SABnzbd, NZBGet gibi) bu kartı okuyup dosyaları toplar.

Bu klasördeki sürüm, orijinal ngPost v4.16'nın **Rust ile yeniden yazılmış** hâlidir. Amaç
birebir aynı işi yapmak: aynı komutlar, aynı `ngPost.conf` ayarları, aynı çıktı, aynı çıkış kodları.
Arayüz yok (GUI yok), sadece komut satırı var.

## İndirme (hazır exe)

Kendin derlemek istemiyorsan hazır tek dosyalık exe'yi indir:

- **İndir:** [ngpost-rs.exe](https://github.com/hayalperestr/ngpost-rs/releases/latest/download/ngpost-rs.exe)
- **Sürüm:** 4.16.0 (Windows x64)
- **Boyut:** yaklaşık 1.1 MB
- **SHA-256:** `482497a00263e548ef946b68299bb0fe7566e5da3779953d1dfa54fcdbe0369d`

Exe kendi kendine yeter: tek koşul 64 bit Windows 10 veya üstü; yanına DLL koymak ya
da VC++ Redistributable kurmak gerekmez. Exe'yi bir klasöre koy, o klasörde terminal aç
ve `ngpost-rs.exe --help` çalıştır. `ngPost.conf` ayar dosyası komutu çalıştırdığın
klasörde aranır (başka yerdeki dosya için `-c <yol>` ver). Dış araçlar sadece ilgili
özellik için gerekir: `--compress` için `Rar.exe`, `--gen_par2` için `par2.exe`.

```powershell
.\ngpost-rs.exe -S "kullanici:sifre@@@news.sunucun.com:563:4:ssl" -g alt.binaries.test ^
  -i "C:\paylas\film.mkv" -o "C:\nzb\film.nzb"
```

Kılavuzun geri kalanı, derlenmiş exe için de aynen geçerlidir.

---

## 1. Derleme

Bilgisayarda Rust kurulu olmalı. Sonra bu klasörde:

```powershell
cargo build --release --offline
```

Çıkan program: `target\release\ngpost-rs.exe`. İstersen adını `ngPost.exe` yapıp
kullanabilirsin (yardım metni programın kendi adını basar, sorun olmaz).

Hızlı bir derleme yeterliyse `cargo build --offline` da olur; program `target\debug\ngpost-rs.exe` altına çıkar.

Dışarıdan iki şey kullanılır:

| Araç | Ne için | Nereden |
|---|---|---|
| RAR (veya 7-Zip) | Sıkıştırma, şifreleme, parçalama | WinRAR kurulumu (`Rar.exe`) |
| par2 (`par2.exe`) | Onarım dosyası üretmek | ngPost ile gelen `par2cmdline` klasörü |

Sıkıştırma için RAR yolunu **vermek zorundasın** (`RAR_PATH` veya `--rar_path`); yoksa
`Error: you must provide the RAR path` alırsın. par2 için yol vermezsen program önce kendi
klasöründeki `par2.exe`'ye, o da yoksa PATH'teki `par2.exe`'ye bakar.

---

## 1b. Başka bilgisayara vermek

Program tek dosyadır: `target\release\ngpost-rs.exe`'yi kopyalayıp arkadaşına verebilirsin,
yanına DLL koymak gerekmez. C çalışma zamanı exe'nin içine gömülüdür (`.cargo\config.toml`
içindeki `crt-static` ayarı sayesinde), yani karşı tarafta "VC++ Redistributable" kurulu olması
gerekmez. Tek koşul **64 bit Windows 10 veya üstü**.

Karşı taraf için gerekenler:

| Durum | Gereken |
|---|---|
| Düz post (sıkıştırma yok) | Sadece exe |
| Sıkıştırma / şifreleme / parçalama | WinRAR kurulu olmalı (`Rar.exe`), yolu `RAR_PATH` ile verilir |
| par2 onarım dosyası | `par2.exe`; ya `PAR2_PATH` ile yol verilir ya da exe'nin yanına konur |
| Sunucu bilgisi | `ngPost.conf` dosyası (kendi sunucu/şifresi) veya komut satırında `-S` |

`ngPost.conf` yoksa program çalışır ama "The default config file doesn't exist" uyarısı verip
varsayılanlarla devam eder; o zaman sunucu bilgisini `-S` ile vermen gerekir. Arkadaşına exe'nin
yanında kendi ayarlarıyla bir `ngPost.conf` hazırlamasını söyle (bkz. bölüm 3 ve 4).

İmzasız bir exe olduğu için Windows ilk çalıştırmada "Windows korumalı bilgisayarınızı korudu"
uyarısı gösterebilir: *Ek bilgi* -> *Yine de çalıştır*.

---

## 2. En kısa çalışan örnek

Elinde bir dosya var, bir sunucun var. Tek satır:

```powershell
.\ngpost-rs.exe -S "kullanici:sifre@@@news.sunucun.com:563:4:ssl" ^
  -g alt.binaries.test -f ben@ornek.com ^
  -i "C:\paylas\film.mkv" -o "C:\nzb\film.nzb"
```

Burada:

- `-S` sunucu bilgisi: `kullanıcı:şifre@@@host:port:bağlantı_sayısı:ssl`
  (`nossl` yazarsan şifresiz bağlanır, 119 portu)
- `-g` hangi gruba (newsgroup) gönderileceği, virgülle ayrılır, boşluk yok
- `-f` gönderen adresi (vermezsen rastgele üretilir)
- `-i` yüklenecek dosya veya klasör (birden çok kez yazılabilir)
- `-o` çıkacak NZB dosyası (vermezsen NZB, config'deki `nzbPath` klasörüne, ilk girdinin adıyla düşer;
  `nzbPath` de yazılmamışsa komutu çalıştırdığın klasöre)

Program bittiğinde `C:\nzb\film.nzb` hazır olur.

---

## 3. Ayar dosyası: `ngPost.conf`

### Nerede aranır?

1. `-c <yol>` verdiysek: o dosya. Okunamazsa program hata verip **2** ile çıkar.
2. Vermediysek: **komutu çalıştırdığın klasördeki** `ngPost.conf`.
   Bulursa `Using default config file: ngPost.conf` yazar.
3. O da yoksa `The default config file doesn't exist:  "ngPost.conf"` uyarısını verir
   ve **varsayılan değerlerle** devam eder — yani ayar dosyası zorunlu değil.

> Not: dosya, exe'nin yanında değil, komut satırının bulunduğu klasörde aranır. Exe'yi başka
> yerden çalıştırıyorsan `-c` ile tam yolu ver.

### Biçim

- Her satır `ANAHTAR = değer`. Anahtar büyük/küçük harf duyarsız.
- `#` ile başlayan satırlar yorum.
- `[SERVER]` satırı yeni bir sunucu bloğu başlatır. Birden çok `[SERVER]` bloğu = birden çok sunucu.
- Bilinmeyen anahtarlar sessizce yok sayılır.
- Büyük/küçük harf fark etmez ama **alt çizgi önemli**: doğru yazım `nzbPath`; `NZB_PATH`
  (alt çizgili) tanınmaz ve hiçbir uyarı vermeden yok sayılır. Aynı şekilde `TMP_DIR`,
  `RAR_PATH` gibi anahtarlar alt çizgili, `article_size`, `thread`, `msg_id` gibi anahtarlar
  alt çizgisiz — aşağıdaki tabloyu birebir kullan.

### Örnek dosya

```ini
# ---- genel ----
LANG            = EN
nzbPath         = C:\nzb
TMP_DIR         = C:\temp\ngpost
GROUPS          = alt.binaries.test,alt.binaries.misc
GROUP_POLICY    = ALL
FROM            = ben@ornek.com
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

# ---- sıkıştırma / par2 ----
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

# ---- otomatik mod ----
MONITOR_NZB_FOLDERS   = false
MONITOR_EXTENSIONS    =
MONITOR_IGNORE_DIR    = false
MONITOR_SEC_DELAY_SCAN = 1

# ---- post sonrası ----
POST_HISTORY    = C:\ngpost\history.csv
FIELD_SEPARATOR = ;
NZB_UPLOAD_URL  =

# ---- ağ ----
# PROXY_SOCKS5  = kullanici:sifre@127.0.0.1:1080

# ---- sunucular ----
[SERVER]
HOST        = news.sunucun.com
PORT        = 563
SSL         = true
USER        = kullanici
PASS        = sifre
CONNECTION  = 8
ENABLED     = true
NZBCHECK    = false
```

Değerlerin sağına yorum yazma; `#` sadece satır başında yorumdur (satır içi yorum desteklenmez).

---

## 4. Ayar anahtarları sözlüğü

### Genel

| Anahtar | Varsayılan | Ne yapar |
|---|---|---|
| `LANG` | EN | Arayüz dili. EN, FR, DE, ES, NL, PT, ZH. Bilinmeyen kod -> İngilizce. |
| `nzbPath` | boş (= komutu çalıştırdığın klasör) | NZB'nin yazılacağı klasör. Verilirse ve yazılamıyorsa çıkış 2. |
| `GROUPS` | alt.binaries.test, alt.binaries.misc | Hedef gruplar, virgülle. |
| `GROUP_POLICY` | ALL | ALL: hepsi her posta. EACH_POST: her post için ilk grup. EACH_FILE: her dosya için ilk grup. |
| `FROM` | yok (rastgele) | Gönderen adresi. |
| `GEN_FROM` | false | Her post için yeni rastgele adres (`--gen_from`). |
| `THREAD` | CPU sayısı | İş parçacığı sayısı. |
| `ARTICLE_SIZE` | 716800 | Article başına bayt. |
| `MSG_ID` | ngPost | Message-ID'nin @ sonrası. |
| `RETRY` | 5 | Başarısız article tekrar sayısı. |
| `DISP_PROGRESS` | NONE | NONE / BAR / FILES. |
| `OBFUSCATE` | false | Konuları gizler. `true` veya `article` yazılabilir. NZB'yi kaybedersen postu bulamazsın. |
| `NZB_RM_ACCENTS` | false | NZB içindeki dosya adlarından aksanları atar. |
| `LOG_IN_FILE` | false | Logu dosyaya da yazar. |
| `SOCK_TIMEOUT` | 30 | Soket zaman aşımı (saniye). |
| `RESUME_WAIT` | 30 | Kopan bağlantı için bekleme (saniye). |
| `NO_RESUME_AUTO` | false | true ise kopunca yeniden denemez, vazgeçer. |
| `PREPARE_PACKING` | false | Sıkıştırmayı önceden hazırlar (bu sürümde sırayla). |

### Sıkıştırma ve par2

| Anahtar | Varsayılan | Ne yapar |
|---|---|---|
| `RAR_PATH` | yok | `Rar.exe` yolu. Yolun içinde "7z" geçerse 7-Zip olarak kullanılır. |
| `RAR_EXTRA` | boş | Rar'a eklenecek parametreler. |
| `RAR_SIZE` | 0 | Parça boyu MB. 0 = bölme yok. |
| `RAR_MAX` | 99 | En çok parça sayısı (aşılırsa parça boyu büyütülür). |
| `RAR_NAME` / `RAR_PASS` | boş | Sabit arşiv adı / şifresi. |
| `LENGTH_NAME` / `LENGTH_PASS` | 17 / 13 | Rastgele ad / şifre uzunluğu. |
| `KEEP_RAR` | false | Post sonrası geçici arşivi sakla. |
| `RAR_NO_ROOT_FOLDER` | false | Klasör sıkıştırırken kök klasörü arşive koyma. |
| `PAR2_PCT` | 0 | Onarım yüzdesi. 0 = par2 üretilmez. |
| `PAR2_PATH` | yok | `par2.exe` yolu. Verilmezse exe'nin yanındaki `par2.exe`, o da yoksa PATH aranır. |
| `PAR2_ARGS` | boş | par2'ye verilecek hazır parametreler (yüzde yerine). |
| `PACK` | boş | `--pack` ile kullanılacak anahtar listesi: COMPRESS, GEN_NAME, GEN_PASS, GEN_PAR2. |
| `TMP_DIR` | boş | Geçici dosyaların yeri. |
| `TMP_RAM` | yok | RAM disk klasörü. Sığıyorsa geçici dosyalar buraya yazılır. |
| `TMP_RAM_RATIO` | 1.1 | RAM disk için gereken boş alan çarpanı. 1.1-2.0 arası olmalı. |

### Otomatik mod ve post sonrası

| Anahtar | Varsayılan | Ne yapar |
|---|---|---|
| `MONITOR_NZB_FOLDERS` | false | İzlenen klasörün içine de NZB bırakır. |
| `MONITOR_EXTENSIONS` | boş | Virgüllü uzantı listesi; bu uzantılı yeni dosyalar yok sayılır. |
| `MONITOR_IGNORE_DIR` | false | İzlerken yeni klasörleri yok sayar (sadece dosyalar). |
| `MONITOR_SEC_DELAY_SCAN` | 1 | Tarama aralığı, saniye (1-120). |
| `POST_HISTORY` | yok | Her postu CSV'ye ekler. |
| `FIELD_SEPARATOR` | ; | CSV ayırıcısı. |
| `NZB_UPLOAD_URL` | yok | NZB'yi ftp/http/https adrese yükler. |
| `NZB_POST_CMD` | yok | Post bitince kabuk komutu çalıştırır (birden çok kez yazılabilir). |
| `SHUTDOWN_CMD` | yok | Her şey bitince çalışacak komut (örn. makineyi kapat). |
| `PROXY_SOCKS5` | yok | NNTP bağlantılarını SOCKS5 proxy üzerinden geçirir: `[kullanıcı:şifre@]host:port`. |

### `NZB_POST_CMD` yer tutucuları

Komut çalıştırılmadan önce şunlar doldurulur:

| Yer tutucu | Değer |
|---|---|
| `__nzbPath__` | NZB'nin tam yolu |
| `__nzbName__` | NZB adı (uzantısız) |
| `__groups__` | gruplar, virgülle |
| `__rarName__` | arşiv adı (yoksa boş) |
| `__rarPass__` | arşiv şifresi (yoksa boş) |
| `__sizeInByte__` | gönderilen toplam bayt |
| `__nbFiles__` | dosya sayısı |
| `__nbArticles__` | article sayısı |
| `__nbArticlesFailed__` | başarısız article sayısı |

Örnek: `NZB_POST_CMD = curl -T __nzbPath__ https://ornek/upload?pass=__rarPass__`

---

## 5. Komut satırı seçenekleri

Listeyi görmek için: `ngpost-rs.exe --help`

### Genel

| Seçenek | Ne yapar |
|---|---|
| `--help` | Yardımı basar, çıkar. |
| `-v`, `--version` | Sürümü basar. |
| `-c`, `--conf <dosya>` | Ayar dosyası. |
| `-d`, `--debug` | Ayrıntılı çıktı. |
| `--fulldebug` | Daha da ayrıntılı. |
| `-l`, `--lang <kod>` | Dil (EN/FR/DE/ES/NL/PT/ZH). |
| `-q`, `--quiet` | Sessiz mod: config satırını, debug ayrıntısını ve ilerleme göstergesini kapatır (post başlangıç/özet satırları yine basılır, hatalar stderr'e gider). |
| `--disp_progress NONE/BAR/FILES` | İlerleme gösterimi. |
| `--check <nzb>` | NZB'deki article'lar Usenet'te var mı diye sorar (nzbCheck). |

### Girdi / çıktı

| Seçenek | Ne yapar |
|---|---|
| `-i`, `--input <yol>` | Dosya veya klasör. Birden çok kez yazılabilir. |
| `-o`, `--output <dosya>` | NZB yolu. Verilmezse `nzbPath` içine, ilk girdinin adıyla. |
| `-x`, `--obfuscate` | Konuları gizler. |
| `-g`, `--groups <liste>` | Gruplar, virgülle, boşluksuz. |
| `-m`, `--meta <veri>` | Header'a ek bilgi, örn. `password=qwerty42`. Birden çok kez. |
| `-f`, `--from <adres>` | Gönderen. |
| `-a`, `--article_size <bayt>` | Article boyu. |
| `-z`, `--msg_id <imza>` | Message-ID imzası. |
| `-r`, `--retry <sayı>` | Tekrar sayısı. |
| `-t`, `--thread <sayı>` | İş parçacığı sayısı. |
| `--gen_from` | Her posta rastgele adres. |

### Otomatik mod

| Seçenek | Ne yapar |
|---|---|
| `--auto <klasör>` | Klasörü tarar, **her dosya/klasörü ayrı post** eder. `--compress` (veya `--gen_par2`) şart. Birden çok kez. |
| `--monitor <klasör>` | Klasörü izler, gelen her yeni dosya/klasörü ayrı post eder. `--compress` şart (istisna: `--gen_par2` + `MONITOR_IGNORE_DIR`). Çıkmak için Ctrl+C. |
| `--rm_posted` | Post edilen dosya/klasörü siler. Sadece `--auto`/`--monitor` ile. |
| `--pack` | `PACK` listesindeki anahtarları açar. |

### Sıkıştırma / par2

| Seçenek | Ne yapar |
|---|---|
| `--compress` | RAR veya 7z ile sıkıştırır. |
| `--gen_par2` | par2 üretir (`PAR2_PCT` veya `PAR2_ARGS` gerekir). |
| `--rar_path <yol>` | `Rar.exe` (veya `7z.exe`). |
| `--rar_size <MB>` | Parça boyu. |
| `--rar_max <sayı>` | En çok parça. |
| `--rar_name <ad>` | Sabit arşiv adı. |
| `--rar_pass <şifre>` | Sabit şifre. |
| `--gen_name` | Rastgele arşiv adı. |
| `--gen_pass` | Rastgele şifre. |
| `--length_name <n>` | Ad uzunluğu. |
| `--length_pass <n>` | Şifre uzunluğu. |
| `--rar_no_root_folder` | Kök klasörü arşive katmaz. |
| `--par2_pct <yüzde>` | Onarım yüzdesi. |
| `--par2_path <yol>` | `par2.exe` yolu. |
| `--tmp_dir <klasör>` | Geçici klasör. |

### Sunucu

| Seçenek | Ne yapar |
|---|---|
| `-S`, `--server <tanım>` | Tek satırda sunucu: `(kullanıcı:şifre@@@)?host:port:bağlantı:(no)?ssl`. Birden çok kez. |
| `-h`, `--host <host>` | Sunucu adı. **`-P`, `-s`, `-u`, `-p`, `-n` sadece `-h` verilince dikkate alınır.** |
| `-P`, `--port <port>` | Port (SSL'de varsayılan 563, değilse 119). |
| `-s`, `--ssl` | SSL kullan. |
| `-u`, `--user <ad>` | Kullanıcı adı. |
| `-p`, `--pass <şifre>` | Şifre. |
| `-n`, `--connection <sayı>` | Bağlantı sayısı. |

`-S` / `-h` verilirse config'deki sunucular **yok sayılır**. Hiçbiri verilmezse config'deki
`[SERVER]` blokları kullanılır.

---

## 6. Tarifler

### a) Düz post (sıkıştırma yok)

```powershell
.\ngpost-rs.exe -S "user:pass@@@news.sunucun.com:563:6:ssl" -g alt.binaries.test ^
  -i "C:\paylas\dosya1.mkv" -i "C:\paylas\dosya2.mkv" -o "C:\nzb\ikili.nzb"
```

İki dosya tek NZB'de, tek post olarak gider. `-i` ile klasör verirsen **içindeki dosyalar**
(yalnızca o klasörün kendi dosyaları, alt klasörler değil) gider.

### b) Şifrele + adı gizle + par2

```powershell
.\ngpost-rs.exe -S "user:pass@@@news.sunucun.com:563:4:ssl" -g alt.binaries.test ^
  --compress --gen_name --gen_pass --gen_par2 --par2_pct 10 ^
  --rar_path "C:\Program Files\WinRAR\Rar.exe" --rar_size 500 ^
  -i "C:\paylas\film" -o "C:\nzb\film.nzb"
```

Sonuç: rastgele adlı, rastgele şifreli, 500 MB'lık parçalara bölünmüş bir arşiv + %10 par2.
Dosya/şifre `POST_HISTORY` ve `NZB_POST_CMD` yer tutucularında da görünür.

Arşiv adı-şifresi rastgele üretildiği için **bir yere yaz**.

### c) `--auto`: klasördeki her şeyi ayrı ayrı post et

```powershell
.\ngpost-rs.exe --auto "C:\paylas\gelen" --pack --rm_posted --disp_progress FILES
```

`--pack` burada config'deki `PACK = COMPRESS,GEN_NAME,GEN_PASS,GEN_PAR2` satırını devreye
sokar. `--rm_posted` post edileni siler. `FILES` her dosya için bir satır basar.

Klasörün içinde 10 dosya varsa 10 ayrı NZB ve 10 ayrı post oluşur.

### d) `--monitor`: klasörü izle, yeni geleni post et

```powershell
.\ngpost-rs.exe --monitor "C:\paylas\inbox" --pack --rm_posted --disp_progress FILES
```

Program açık kalır, klasöre düşen her yeni dosya/klasör otomatik post edilir. Kapatmak için Ctrl+C.

- `MONITOR_EXTENSIONS = .part,.tmp` -> bu uzantılılar yok sayılır (yarım inen dosyalar).
- `MONITOR_IGNORE_DIR = true` -> yeni klasörler yok sayılır, sadece dosyalar post edilir.
- `MONITOR_NZB_FOLDERS = true` -> NZB de izlenen klasöre bırakılır.

### e) `--check`: post gerçekten duruyor mu?

```powershell
.\ngpost-rs.exe --check "C:\nzb\film.nzb"
```

NZB'deki article'ları sunucuda sorar. Hangi sunucunun kullanılacağı: config'de
`NZBCHECK = true` olan `[SERVER]` bloğu. Böyle bir sunucu yoksa program config'deki ilk
sunucuya düşer (orijinal bu durumda takılır — farklar bölümü).

### f) RAM disk kullan

```ini
TMP_RAM = R:\ngpost
TMP_RAM_RATIO = 1.2
```

Sıkıştırma/par2 geçici dosyaları, RAM diskte yeterli yer varsa oraya yazılır (`Using TMP_RAM
path as temporary folder. Post size: ...`). Yer yetmezse uyarı verir ve `TMP_DIR`'e döner.

### g) SOCKS5 proxy arkasından

```ini
PROXY_SOCKS5 = kullanici:sifre@127.0.0.1:1080
```

Bu sürümde NNTP bağlantısı **gerçekten** proxy üzerinden gider.

### h) Bittikten sonra bir şey çalıştır

```ini
NZB_POST_CMD = curl -s -T __nzbPath__ https://ornek/upload
SHUTDOWN_CMD = shutdown /s /t 60
```

---

## 7. Çıkış kodları

| Kod | Anlamı |
|---|---|
| 0 | Başarılı. |
| 1 | Çalışma zamanı hatası. En sık: hiç NNTP sunucusu yok (`Error: there are no NntpConnection...`). Ayrıca ayar dosyası okunup işlenemediğinde. |
| 2 | Ayar hatası: `TMP_RAM` klasör değil/yazılamıyor, `TMP_RAM_RATIO` 1.1-2.0 dışında, `nzbPath` yazılamıyor, `PROXY_SOCKS5` biçimi bozuk, `NZB_UPLOAD_URL` desteklenmeyen protokol, `-c` dosyası okunamadı. |
| 3 | Bilinmeyen seçenek (`Error syntax: Unknown option '...'`). |
| 4 | Seçenek verilmiş ama girdi yok (`-i`, `--auto`, `--monitor` hiçbiri yok). Hiç argüman vermeden çalıştırırsan yardım basılır ve kod 0 olur. |
| 5 | `--rm_posted` (`--del`) `--auto`/`--monitor` olmadan kullanılmış. |
| 6 | `--auto` sıkıştırma/par2 olmadan. |
| 7 | `--auto` argümanı klasör değil. |
| 8 | `--monitor` sıkıştırma olmadan (ve `MONITOR_IGNORE_DIR` yok). |
| 9 | `--monitor` argümanı klasör değil. |
| 10 | `-t` tam sayı değil. |
| 11 | `-a` tam sayı değil. |
| 12 | `-r` tam sayı değil. |
| 13 | par2 istenmiş ama `PAR2_PCT` 0 ve `PAR2_ARGS` boş. |
| 14 | `-S` biçimi bozuk. |
| 15 | `-P` tam sayı değil (sadece `-h` ile). |
| 16 | `-n` tam sayı değil (sadece `-h` ile). |
| 17 | Girdi okunamıyor, ya da sıkıştırmasız modda klasörde dosya yok. |

Kontroller yukarıdaki sırayla yapılır; birden çok hata varsa **ilk** uyanın kodunu alırsın
(örn. `--monitor` hem klasör değilse hem sıkıştırma yoksa 8 alırsın, `--compress` ekleyince 9).

---

## 8. Çıktıyı okumak

### Düz post

```
Using default config file: ngPost.conf


[11:01:25.014] Start posting: big.nzb
[11:01:25.014] Number of available Nntp Connections: 2

[11:01:25.014] Upload size: 4.88 kB in 00:00:00.010 (0 sec)                  => average speed: 452.48 kB/s (2 connections on 4 threads)
[11:01:25.014] nzb file: C:/nzb/big.nzb
```

Satır satır:

| Satır | Anlamı |
|---|---|
| `Start posting: big.nzb` | Bu postun NZB adı. |
| `Number of available Nntp Connections: 2` | Açılan toplam bağlantı. |
| `Upload size: 4.88 kB in 00:00:00.010 (0 sec)` | Gönderilen bayt, süre. |
| `=> average speed: 452.48 kB/s (2 connections on 4 threads)` | Ortalama hız, bağlantı ve iş parçacığı sayısı. |
| `nzb file: ...` | Yazılan NZB. |

### Sıkıştırmalı post

Sıkıştırmada araya arşiv satırı girer:

```
[11:01:49.553] Start posting: a.nzb
[11:01:49.553] Compressing files: Rar.exe a -ep1 -m0 -idp -v42m tmp/a/a.rar C:/paylas/in/a.txt

********

[11:01:49.611] Number of available Nntp Connections: 2

[11:01:49.629] Upload size: 1.24 kB in 00:00:00.014 (0 sec)                  => average speed:  84.09 kB/s (2 connections on 4 threads)
[11:01:49.629] nzb file: a.nzb
[11:01:49.629] file: a.nzb, rar name: a
```

`********` satırları Rar'ın çalıştığını gösterir (her yıldız bir çıktı parçası). Arşivde şifre
varsa son satır `file: a.nzb, rar name: a, rar pass: <şifre>` olur.

### İlerleme göstergeleri

`--disp_progress BAR` — tek satır, üzerine yazar:

```
[==================================================] 100 % (1 / 1) avg. speed: 479.98 kB/s
```

Parantez içi **article sayısı**dır (bayt değil).

`--disp_progress FILES` — her dosya bitince bir satır:

```
[11:02:53.037][avg. speed: 521.06 kB/s] <<<<< [1/1] a.bin
```

`[1/1]` = kaçıncı dosya / toplam dosya.

### `-d` (debug)

Ayrıntı satırları eklenir: hangi dosya sıkıştırılıyor, hangi geçici klasör kullanıldı, her
article'ın message-id'si gibi bilgiler. `--fulldebug` daha da fazlasını basar.

### `--auto` / `--monitor`

Her post ayrı ayrı, aynı bloklarla basılır. Başta izlenen klasör duyurulur:

```
===> Auto dir: C:/paylas/gelen
```

---

## 9. Sorun giderme

| Belirti | Sebep / çözüm |
|---|---|
| `Error: there are no NntpConnection...` | Sunucu tanımı yok. `-S`, `-h` veya config'de `[SERVER]` ekle. |
| `Error Socket: Connection refused` + `we lost all the connections...` | Sunucu adresi/portu yanlış veya sunucu kapalı. 563/SSL ve 119/düz port eşleşmesini kontrol et. |
| `the nzbPath '...' is not writable...` (çıkış 2) | `nzbPath` klasörü yok ya da yazma izni yok. |
| `TMP_RAM should be a directory!...` | `TMP_RAM` var olmayan bir yol gösteriyor. |
| `Couldn't use TMP_RAM as there is not enough space...` | RAM disk dolu; `TMP_RAM_RATIO` küçült veya RAM diski büyüt. Program `TMP_DIR`'e düşer. |
| `The temporary directory '...' already exists...` | Aynı arşiv adıyla eski bir geçici klasör kalmış. Sil, ya da `--gen_name` kullan. |
| `Error: you must provide the RAR path...` | `--compress` var ama `RAR_PATH`/`--rar_path` yok. |
| `can't generate par2 if the redundancy percentage is null` (çıkış 13) | `--gen_par2` var, `PAR2_PCT` 0. Yüzde ver veya `PAR2_ARGS` gir. |
| `--auto only works with --compress or --gen_par2...` (çıkış 6) | `--auto` için sıkıştırma ya da par2 şart. `--pack` kullanıyorsan `PACK`'ta COMPRESS/GEN_PAR2 olmalı. |
| `--monitor only works with --compress...` (çıkış 8) | `--monitor` için `--compress` şart. İstisna: `--gen_par2` + `MONITOR_IGNORE_DIR = true`. |
| `the input folder '...' has no files...` (çıkış 17) | Sıkıştırmasız modda klasörün kendi dosyaları yok (alt klasörler sayılmaz). `--compress` ekle ya da doğru klasörü ver. |
| Türkçe karakterler bozuk | Çıktı, Windows'un sistem kod sayfasıyla yazılır (orijinalin davranışı). Konsolun kod sayfası sistemle aynı olsun: bu makinede `chcp 1254`. |
| `No file or folder found to post` (çıkış 1) | `--auto`/`--monitor` klasöründe post edilecek dosya yok. |
| `--check` sonuç vermiyor | `NZBCHECK = true` olan bir `[SERVER]` bloğu gerekir. |

---

## 10. Orijinalden bilinen farklar

Bu sürüm bilerek şu noktalarda ayrılır:

- **GUI yok.** Argümansız çalıştırınca orijinal pencereyi açar; bu sürüm yardımı basıp çıkar.
- **Başlangıçta sürüm kontrolü yok** (orijinal GitHub'a bakıp yeni sürüm arar).
- **`PROXY_SOCKS5` gerçekten çalışır.** Orijinalde bu ayar sadece kendi sürüm kontrolünü
  proxy'den geçirir, NNTP bağlantısı yine doğrudan gider.
- **`-d` çıktısı** birebir aynı değil (ek satırlar/diziliş farkı olabilir).
- **`--check`**, `NZBCHECK` sunucusu yoksa ilk sunucuya düşer (orijinal takılır).
- **`PREPARE_PACKING`** sırayla çalışır (orijinal paralel hazırlar).
- **Çok dosyalı `FILES` gösterimi**: orijinal, bir bağlantı işini erken bitirince istatistik
  bloğunu satırların arasında tekrar basabilir; bu sürüm her `<<<<<` satırını kendi dosyası
  bitince basar, özeti sonda bir kez verir.

Bunların dışında komut satırı, ayar dosyası, çıktı ve çıkış kodları orijinalle aynıdır.

---

## 11. Geliştirici notu: doğrulama

Bu port, orijinal v4.16 ile **gerçek çıktı karşılaştırması** yapılarak doğrulanır. Test
takımı bu deponun dışında, `C:\ngPost\e2e` altında:

| Dosya | Ne yapar |
|---|---|
| `run-all.cjs` | Uçtan uca vakalar (düz post, sıkıştırma, par2, `--auto`, `--monitor`, BAR/FILES). |
| `cli.cjs cli-cases.json` | Çıkış kodları ve sözdizimi hataları. |
| `clihelp.cjs` | Yardım metni ve argüman yorumlama (bayt bayt). |
| `ram.cjs` | `TMP_RAM` davranışı. |
| `check.cjs` | `--check`. |
| `dead.cjs` | Erişilemeyen sunucu davranışı. |

Testlerin hepsi, kaydeden sahte NNTP sunucuları üzerinden çalışır; gerçek Usenet'e post atmaz.

Rust tarafındaki birim testleri:

```powershell
cargo test --offline
```

---

## Kısa referans kartı

```text
Sunucu       -S "user:pass@@@host:port:bağlantı:ssl"   (veya config [SERVER])
Girdi        -i <dosya|klasör>      Çıktı   -o <nzb>
Grup         -g alt.binaries.x,y
Sıkıştır    --compress --gen_name --gen_pass --gen_par2 --par2_pct 10
Otomatik    --auto <klasör> | --monitor <klasör> [--pack] [--rm_posted]
İzleme      --disp_progress NONE|BAR|FILES   -d ayrıntı   -q sessiz
Ayar        -c <dosya>   (yoksa ./ngPost.conf)
```
