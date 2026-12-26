//! Application language for CLI strings (EN, FR, ES, DE, NL, PT, ZH).
//!
//! Captured from ngPost v4.16 by running `-l FR --help`, `-l DE --help`, ...
//! The original prints through QString::toLocal8Bit(), i.e. the system ANSI
//! code page (CP_ACP, cp1254 on the capture machine); the text below is that
//! same output decoded from CP_ACP into UTF-8, verbatim otherwise. The port
//! encodes it back with `crate::util::local_bytes` on write, which reproduces
//! the original bytes -- including its '?' for characters it cannot represent.
//!
//! ZH is the one exception: the original emits `?` for every Chinese
//! character (its output codec cannot represent them), so the ZH help falls
//! back to English — there is nothing usable to embed.
//!
//! `MissingValueAfter` and `ListOptionsHint` are untranslated in the original
//! (English in every language), as are a few option lines inside the FR/DE/ES/
//! NL/PT help (`-a`, `-z`, `-r`, `--length_name`, `--length_pass`).

/// One supported application language.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Lang {
    #[default]
    En,
    Fr,
    Es,
    De,
    Nl,
    Pt,
    Zh,
}

impl Lang {
    /// Two-letter code as printed by `Lang: fr`.
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Fr => "fr",
            Lang::Es => "es",
            Lang::De => "de",
            Lang::Nl => "nl",
            Lang::Pt => "pt",
            Lang::Zh => "zh",
        }
    }
}

/// Parse a `-l`/`lang` value; unknown values fall back to English.
pub fn from_code(s: &str) -> Lang {
    match s.trim().to_ascii_lowercase().as_str() {
        "fr" | "fr_fr" => Lang::Fr,
        "es" | "es_es" => Lang::Es,
        "de" | "de_de" => Lang::De,
        "nl" | "nl_nl" => Lang::Nl,
        "pt" | "pt_pt" | "pt_br" => Lang::Pt,
        "zh" | "zh_cn" | "zh_tw" => Lang::Zh,
        _ => Lang::En,
    }
}

/// Help text in the requested language (`exe` is argv[0]'s file name).
///
/// English comes from [`crate::cli::help`] so it stays byte-identical to the
/// rest of the CLI. ZH is the capture's own output, in which every Chinese
/// character had already been replaced by '?' by the original.
pub fn help(exe: &str, lang: Lang) -> String {
    let text = match lang {
        Lang::En => return crate::cli::help(exe),
        Lang::Fr => HELP_FR,
        Lang::Es => HELP_ES,
        Lang::De => HELP_DE,
        Lang::Nl => HELP_NL,
        Lang::Pt => HELP_PT,
        Lang::Zh => HELP_ZH,
    };
    text.replace("ngPost.exe", exe).replace("{exe}", exe)
}

/// CLI strings whose translation was observed in the captures.
///
/// Strings containing `{path}` or `<opt>` are templates: the caller substitutes
/// the placeholder. English wording follows this port's `main.rs` (so enabling
/// translation cannot change the English output); the translations are whatever
/// the original printed for the same condition.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Msg {
    /// `Syntax error: you need at least one input file or folder with one of these options -i, --auto or --monitor`
    SyntaxErrorNoInput,
    /// Missing NNTP server. Observed original wording: `Error: there are no NntpConnection...`
    NoServer,
    /// Missing newsgroups — never observed from the original (it connects first), English only
    NoGroups,
    /// `Error syntax: Missing value after '<opt>'.` — untranslated in the original
    MissingValueAfter,
    /// `To list the available options use: ngPost --help` — untranslated in the original
    ListOptionsHint,
    /// `The default config file doesn't exist:  "ngPost.conf"` — untranslated in the original
    DefaultConfigMissing,
    /// Unreadable input file; `{path}` is the file name
    InputFileNotReadable,
}

/// Translate one CLI message.
pub fn tr(lang: Lang, key: Msg) -> &'static str {
    match (key, lang) {
        (Msg::SyntaxErrorNoInput, Lang::Fr) => {
            "Erreur de syntaxe: il faut au moins un fichier ou dossier d'entrée avec une des options -i, --auto ou --monitor"
        }
        (Msg::SyntaxErrorNoInput, Lang::De) => {
            "Syntaxfehler: Es muss mindestens eine Eingabedatei oder ein Eingabeverzeichnis mittels Parameter -i, --auto oder --monitor angeben werden"
        }
        (Msg::SyntaxErrorNoInput, Lang::Es) => {
            "Error de sintaxis: debes proporcionar al menos un archivo o directorio de entrada usando la opción -i, --auto o --monitor"
        }
        (Msg::SyntaxErrorNoInput, Lang::Nl) => {
            "Syntax fout :--u moet ten minste één invoerbestand of directory opgeven met de optie -i, --auto of --monitor"
        }
        (Msg::SyntaxErrorNoInput, Lang::Pt) => {
            "Sintaxe de erro: você deve fornecer pelo menos um arquivo ou diretório de entrada usando a opção -i, --auto ou --monitor"
        }
        (Msg::NoServer, Lang::Fr) => "Erreur: il ny a pas de connexion Nntp...",
        (Msg::NoServer, Lang::De) => "Fehler: es gibt keine NntpConnection...",
        (Msg::NoServer, Lang::Es) => "Error: no hay NntpConnection...",
        (Msg::NoServer, Lang::Nl) => "Fout: er is geen Nntp-verbinding ...",
        (Msg::NoServer, Lang::Pt) => "Erro: não há ConexãoNntp...",
        (Msg::InputFileNotReadable, Lang::Fr) => {
            "Erreur: le fichier d'entrée '{path}' n'est pas lisible..."
        }
        (Msg::InputFileNotReadable, Lang::De) => {
            "Fehler: die Eingabedatei '{path}' ist nicht lesbar..."
        }
        (Msg::InputFileNotReadable, Lang::Es) => {
            "Error: el fichero de entrada '{path}' no se puede leer..."
        }
        (Msg::InputFileNotReadable, Lang::Nl) => {
            "Fout: het invoerbestand {path} is niet leesbaar..."
        }
        (Msg::InputFileNotReadable, Lang::Pt) => {
            "Erro: o arquivo de entrada '{path}' não é legível..."
        }
        (Msg::SyntaxErrorNoInput, Lang::En | Lang::Zh) => {
            // Measured directly: running the original with options but no input
            // prints this wording (the FR/DE/... captures above are the same
            // condition in their own language).
            "Error syntax: you should provide at least one input file or directory using the option -i, --auto or --monitor"
        }
        (Msg::NoServer, Lang::En | Lang::Zh) => "Error: there are no NntpConnection...",
        (Msg::NoGroups, _) => "No newsgroups provided (use -g or GROUPS in the config)",
        (Msg::MissingValueAfter, _) => "Error syntax: Missing value after '<opt>'.",
        (Msg::ListOptionsHint, _) => "To list the available options use: ngPost --help",
        (Msg::DefaultConfigMissing, _) => "The default config file doesn't exist:  \"ngPost.conf\"",
        (Msg::InputFileNotReadable, Lang::En | Lang::Zh) => {
            "Error: the input file '{path}' is not readable..."
        }
    }
}

const HELP_FR: &str = r#"ngPost est un posteur pour Usenet en ligne de commande ou via une interface graphique développé en C++11/Qt5:
Il a été conçu pour être le plus rapide possible et offrir toutes les fonctionnalités utiles pour poster facilement et en toute sécurité.

Voici la liste des principales fonctionnalités et atouts de ngPost:
    - compression (utilisant rar en tant qu'application externe) et génération des par2 avant de poster!
    - scan de dossier(s) afin de poster chaque fichier/dossier individuellement après les avoir compressés
    - surveillance de dossier(s) afin de poster chaque nouveau fichier/dossier individuellement après les avoir compressés
    - suppression automatique des fichiers/dossiers une fois postés (uniquement avec --auto et --monitor)
    - génération du fichier nzb
    - mode invisible: obfuscation complète des Articles : impossible de (re)trouver un post sans avoir le fichier nzb
    - ...
pour plus de détails, cf https://github.com/mbruel/ngPost

Si vous souhaitez traduire ngPost dans votre langue, contactez moi sur Matthieu.Bruel@gmail.com, la procédure est simple

Syntaxe: ngPost.exe (options)* (-i <file or folder> | --auto <folder> | --monitor <folder>)+
	--help             : Aide: afficher la syntaxe
	-v or --version    : version de l'application
	-c or --conf       : utilisation d'un fichier de configuration autre que celui par défaut ($HOME/.ngPost ou ngPost.conf sous Windows)
	--disp_progress    : affichage de la progression en ligne de commande: NONE (défaut), BAR (barre de progression) ou FILES (log à chaque upload de fichier)
	-d or --debug      : affiche extra infos
	--fulldebug        : affiche toutes les infos de debug
	-l or --lang       : langue de l'application (EN, FR, ES ou DE)
	--check            : vérification du fichier nzb (test si les articles sont présents sur Usenet) cf https://github.com/mbruel/nzbCheck
	-q or --quiet      : mode silencieux (aucune sortie sur stdout)

// post automatique (scan et/ou surveillance du dossier auto)
	--auto             : Scan du dossier en paramètre et post de chaque fichier/dossier individuellement. L'option de compression est obligatoire
	--monitor          : Surveillance du dossier en paramètre et post de chaque nouveau fichier/dossier. L'option de compression est obligatoire
	--rm_posted        : supression des fichiers/dossiers une fois postés. Uniquement avec les option --auto ou --monitor.

// post rapide (plusieurs fichiers ou dossiers)
	-i or --input      : fichier(s) ou dossier(s) à poster. Post rapide. Si dossier, son contenu sera posté (sans recursivité)
	-o or --output     : chemin complet du fichier nzb
	-x or --obfuscate  : obfuscation des Articles. ATTENTION, avec cette option, il est impossible de (re)trouver un post sans le fichier nzb
	-g or --groups     : liste de newsgroup où poster (séparés par une virgule et sans espaces)
	-m or --meta       : extra metadata (typiquement "password=azerty42"). pour poster des archives avec mot de passe (fait avant ngPost)
	-f or --from       : posteur si vous ne voulez pas un généré aléatoirement
	-a or --article_size: article size (default one: 716800)
	-z or --msg_id     : msg id signature, after the @ (default one: ngPost)
	-r or --retry      : number of time we retry to an Article that failed (default: 5)
	-t or --thread     : nombre de Threads (les connexions sont distribuées parmis eux)
	--gen_from         : générer un email aléatoire pour chaque Post (--auto et --monitor)

// pour la compression et le support des fichiers par2
	--tmp_dir          : dossier temporaire où les archives sont créées ainsi que les par2
	--rar_path         : chemin d'accès complet de l'exécutable RAR
	--rar_size         : taille en Mo des volumes RAR (0 équivalent à un seul fichier RAR)
	--rar_max          : nombre maximum de volumes RAR
	--par2_pct         : pourcentage de redondance des fichiers par2. (0 équivaut à pas de génération de par2)
	--par2_path        : chemin d'accès complet de l'application par2 ou alternative (parpar, multipar...)
	--pack             : Pack les posts en utilisantla configuration PACK contenant un sous ensemble de (COMPRESS, GEN_NAME, GEN_PASS, GEN_PAR2)
	--compress         : compressions des fichiers avec RAR ou 7z
	--gen_par2         : génération des fichiers par2 (avec --compress)
	--rar_name         : nom des archives (avec --compress)
	--rar_pass         : mot de passe de l'archive (avec --compress)
	--gen_name         : génération aléatoire du nom de l'archive (avec --compress)
	--gen_pass         : génération aléatoire du mot de passe de l'archive (avec --compress)
	--length_name      : length of the random RAR name (to be used with --gen_name), default: 17
	--length_pass      : length of the random RAR password (to be used with --gen_pass), default: 13
	--rar_no_root_folder: Supprimer le dossier racine (parent) lors des compressions de dossiers avec RAR

// il est possible de fournir plusieurs serveurs via l'option -S et/ou un UNIQUE serveur avec les paramètres séparés (ils écraseront ceux présents dans le fichier de configuration)
	-S or --server     : NNTP serveur suivant le format (<user>:<pass>@@@)?<host>:<port>:<nbCons>:(no)?ssl
	-h or --host       : serveur NNTP (DNS ou IP)
	-P or --port       : port du serveur NNTP
	-s or --ssl        : cryptage SSL
	-u or --user       : nom d'utilisateur du serveur NNTP
	-p or --pass       : mot de passe du serveur NNTP
	-n or --connection : nombre de connexions du serveur NNTP

Exemples:
  - surveillance d'un dossier: ngPost.exe --monitor /data/folder1 --monitor /data/folder2 --auto_compress --rm_posted --disp_progress files
  - post automatique: ngPost.exe --auto /data/folder1 --auto /data/folder2 --compress --gen_par2 --gen_name --gen_pass --rar_size 42 --disp_progress files
  - avec compression, obfuscation, password et par2: ngPost.exe -i /tmp/file1 -i /tmp/folder1 -o /nzb/myPost.nzb --compress --gen_name --gen_pass --gen_par2
  - avec fichier de configuration: ngPost.exe -c ~/.ngPost -m "password=qwerty42" -f ngPost@nowhere.com -i /tmp/file1 -i /tmp/file2 -i /tmp/folderToPost1 -i /tmp/folderToPost2
  - avec les paramètres d'UN serveur:  ngPost.exe -t 1 -m "password=qwerty42" -m "metaKey=someValue" -h news.newshosting.com -P 443 -s -u user -p pass -n 30 -f ngPost@nowhere.com  -g "alt.binaries.test,alt.binaries.test2" -a 64000 -i /tmp/folderToPost -o /tmp/folderToPost.nzb

Si vous ne fournissez pas le fichier de sortie (nzb file avec l'option -o), il sera créé dans le dossier par défaut nzbPath avec le nom du premier fichier ou dossier donné dans la ligne de commande.
donc pour le second exemple ci-dessus, le nom du nzb serait: /tmp/file1.nzb

"#;

const HELP_ES: &str = r#"ngPost es un publicador binario de Usenet CMD/GUI desarrollado en C++11/Qt5:
Está diseñado para ser lo más rápido posible y ofrecer todas las características principales para publicar datos de forma fácil y segura.

Aquí están las principales características y ventajas de ngPost:
    - comprimir (usando tu binario rar externo) y generar el par2 antes de publicar!
    - escanear la(s) carpeta(s) y publicar cada fichero/carpeta individualmente después de haberlos comprimido
    - monitorizar la(s) carpeta(s) para publicar cada nuevo fichero/carpeta individualmente después de haberlos comprimido
    - auto-borrar ficheros/carpetas una vez publicados (sólo en la línea de comandos con --auto o --monitor)
    - generar el nzb
    - modo invisible: ofuscación completa del artículo, característica única que hace a todos los Arículos completamente irreconocibles sin el nzb
    - ...
para más detalles, véase https://github.com/mbruel/ngPost

Si desea traducir ngPost a su idioma, es fácil, por favor contácteme en Matthieu.Bruel@gmail.com

Sintaxis: ngPost.exe (options)* (-i <file or folder> | --auto <folder> | --monitor <folder>)+
	--help             : Ayuda: sintaxis de la pantalla
	-v or --version    : versión de la aplicación
	-c or --conf       : usar el fichero de configuración (si no se proporciona, intentamos cargar $HOME/.ngPost)
	--disp_progress    : mostrar cmd barra de progreso: NONE (por defecto), BAR o FILES
	-d or --debug      : mostrar información extra
	--fulldebug        : mostrar información de depuración completa
	-l or --lang       : idioma de la aplicación
	--check            : comprobar archivo nzb (si los artículos están disponibles en Usenet) cf https://github.com/mbruel/nzbCheck
	-q or --quiet      : modo silencioso (sin salida en sutdout)

// publicación automatizada (escaneado y/o monitorizando)
	--auto             : analizar el directorio y publicar cada fichero/carpeta por separado. Debes usar --compress, debes añadir --gen_par2, --gen_name y --gen_pass
	--monitor          : monitorizar el directorio y publicar cada nuevo fichero/carpeta. Debes usar --compress, debes añadir --gen_par2, --gen_name y --gen_pass
	--rm_posted        : eliminar el fichero/carpeta una vez que se haya publicado. Debes usar --auto o --monitor con esta opción.

// publicación rápida (varios ficheros/carpetas)
	-i or --input      : fichero de entrada para subir (un solo fichero o directorio), puedes usarlo varias veces
	-o or --output     : ruta del fichero de salida (nzb)
	-x or --obfuscate  : ofuscar los temas de los artículos (CUIDADO, no encontrarás tu publicación si pierdes el fichero nzb)
	-g or --groups     : grupos de noticias donde publicar los ficheros (separados por coma sin espacio)
	-m or --meta       : metadatos extra en el encabezado (típicamente "password=qwerty42")
	-f or --from       : correo electrónico del publicador (uno al azar si no se proporciona)
	-a or --article_size: article size (default one: 716800)
	-z or --msg_id     : msg id signature, after the @ (default one: ngPost)
	-r or --retry      : number of time we retry to an Article that failed (default: 5)
	-t or --thread     : número de Hilos (las conexiones se distribuirán entre ellos)
	--gen_from         : generar correo electrónico nuevo aleatorio para cada Publicación (--auto o --monitor)

// para la compresión y el soporte de par2
	--tmp_dir          : carpeta temporal donde se almacenarán los ficheros comprimidos y el par2
	--rar_path         : Ruta comleta del fichero RAR (aplicación externa)
	--rar_size         : tamaño en MB de los volúmenes RAR (0 por defecto significa NO dividido)
	--rar_max          : número máximo de volúmenes de archivo
	--par2_pct         : porcentaje de redundancia de par2 (0 por defecto significa NO generación de par2)
	--par2_path        : par2 ruta del fichero completa (en caso de autocompilación de ngPost)
	--pack             : Paquete de publicaciones utilizando la definición de config PACK con un subgrupo de (COMPRESS, GEN_NAME, GEN_PASS, GEN_PAR2)
	--compress         : comprimir las entradas usando RAR o 7z
	--gen_par2         : generar par2 (para ser usado con --compress)
	--rar_name         : proporcionar el nombre del fichero RAR (para ser usado con --compress)
	--rar_pass         : proporcionar la contraseña RAR (para ser usada con --compress)
	--gen_name         : generar un nombre RAR aleatorio (para ser usado con --compress)
	--gen_pass         : generar una contraseña RAR aleatoria (para ser usada con --compress)
	--length_name      : length of the random RAR name (to be used with --gen_name), default: 17
	--length_pass      : length of the random RAR password (to be used with --gen_pass), default: 13
	--rar_no_root_folder: Eliminar la carpeta raíz al comprimir con RAR

// puede proporcionar los servidores en una cadena usando -S y/o dividir los parámetros para UN SOLO servidor (esto sobreescribirá el archivo de configuración)
	-S or --server     : El servidor NNTP sigue el formato (<user>:<pass>@@@)?<host>:<port>:<nbCons>:(no)?ssl
	-h or --host       : Nombre del servidor NNTP (o IP)
	-P or --port       : Puerto del servidor de NNTP
	-s or --ssl        : usar SSL
	-u or --user       : Nombre de usuario del servidor NNTP
	-p or --pass       : Contraseña del servidor NNTP
	-n or --connection : número de conexiones del NNTP

Ejemplos:
  - con monitoreo: ngPost.exe --monitor /data/folder1 --monitor /data/folder2 --auto_compress --rm_posted --disp_progress files
  - con publicación automática: ngPost.exe --auto /data/folder1 --auto /data/folder2 --compress --gen_par2 --gen_name --gen_pass --rar_size 42 --disp_progress files
  - con compresión, ofuscación de nombre de fichero, contraseña aleatoria y par2: ngPost.exe -i /tmp/file1 -i /tmp/folder1 -o /nzb/myPost.nzb --compress --gen_name --gen_pass --gen_par2
  - con el fichero de configuración: ngPost.exe -c ~/.ngPost -m "password=qwerty42" -f ngPost@nowhere.com -i /tmp/file1 -i /tmp/file2 -i /tmp/folderToPost1 -i /tmp/folderToPost2
  - con todos los parámetros:  ngPost.exe -t 1 -m "password=qwerty42" -m "metaKey=someValue" -h news.newshosting.com -P 443 -s -u user -p pass -n 30 -f ngPost@nowhere.com  -g "alt.binaries.test,alt.binaries.test2" -a 64000 -i /tmp/folderToPost -o /tmp/folderToPost.nzb

Si no proporciona el fichero de salida (fichero nzb), lo crearemos en el nzbPath con el nombre del primer fichero o carpeta dado en la línea de comandos.
así que en el segundo ejemplo anterior, la nzb sería: /tmp/fichero1.nzb
"#;

const HELP_DE: &str = r#"ngPost Ist ein binärer CMD/GUI Usenet-Poster, der in C++11/Qt5 entwickelt wurde:
Es ist so konzipiert, dass es schnell ist und alle wichtigen Funktionen bietet, um Daten einfach und sicher zu veröffentlichen.

Hier sind die wichtigsten Merkmale und Vorteile von ngPost:
    - Komprimieren (mit Ihrer externen Rar-Binärdatei) und vor dem Posting das Par2 erzeugen!
    - Ordner scannen und jede Datei/jeden Ordner nach der Komprimierung einzeln posten
    - Ordner überwachen, um jede neue Datei/Ordner nach der Komprimierung einzeln zu veröffentlichen
    - automatisches Löschen von Dateien/Ordnern nach der Veröffentlichung (nur in der Befehlszeile mit --auto oder --monitor)
    - Erzeuge die nzb
    - Unsichtbarer Modus: vollständige Artikel-Verschleierung, einzigartiges Merkmal, das alle Artikel ohne die nzb völlig unkenntlich macht
    - ...
Für weitere Einzelheiten, siehe https://github.com/mbruel/ngPost

Wenn Sie ngPost in Ihre Sprache übersetzen möchten, geht das ganz einfach. Kontaktieren Sie mich bitte unter Matthieu.Bruel@gmail.com

Syntax: ngPost.exe (options)* (-i <file or folder> | --auto <folder> | --monitor <folder>)+
	--help             : Hilfe: Syntax anzeigen
	-v or --version    : App-Version
	-c or --conf       : Konfigurationsdatei verwenden (wenn nicht angegeben, versuchen wir, $HOME/.ngPost zu laden)
	--disp_progress    : cmd-Progressbar anzeigen: KEINE (Standard), BAR oder FILES
	-d or --debug      : Zusätzliche Informationen anzeigen
	--fulldebug        : Vollständige Debug-Informationen anzeigen
	-l or --lang       : Sprache der Anwendung
	--check            : NZB-Datei überprüfen (ob die Artikel im Usenet verfügbar sind), siehe https://github.com/mbruel/nzbCheck
	-q or --quiet      : stiller Modus (keine Ausgabe über stdout)

// automatisches Posting (Scannen und/oder Überwachung)
	--auto             : Verzeichnis parsen und jede Datei/jeden Ordner separat posten. Sie müssen --compress verwenden und sollten --gen_par2, --gen_name und --gen_pass hinzufügen
	--monitor          : Verzeichnis überwachen und jede neue Datei/Ordner posten. Sie müssen --compress verwenden und sollten --gen_par2, --gen_name und --gen_pass hinzufügen
	--rm_posted        : Datei/Ordner löschen, sobald sie veröffentlicht wurden. Sie müssen --auto oder --monitor mit dieser Option verwenden.

// schnelles Posten (mehrere Dateien/Ordner)
	-i or --input      : Eingabedatei zum Hochladen (einzelne Datei oder Verzeichnis), Sie können sie mehrfach verwenden
	-o or --output     : Pfad zur Ausgabedatei (nzb)
	-x or --obfuscate  : Die Themen der Artikel verschleiern (Vorsicht, Sie werden Ihren Beitrag nicht finden, wenn Sie die nzb-Datei verlieren)
	-g or --groups     : Newsgroups, in denen die Dateien gepostet werden sollen (Komma ohne Leerzeichen getrennt)
	-m or --meta       : zusätzliche Metadaten im Header (typischerweise "password=qwerty42")
	-f or --from       : Poster-E-Mail (eine zufällige, wenn nicht angegeben)
	-a or --article_size: article size (default one: 716800)
	-z or --msg_id     : msg id signature, after the @ (default one: ngPost)
	-r or --retry      : number of time we retry to an Article that failed (default: 5)
	-t or --thread     : Anzahl der Threads (die Verbindungen werden unter ihnen verteilt)
	--gen_from         : Eine neue zufällige E-Mail für jeden Post generieren (--auto oder --monitor)

// für Kompression und par2-Unterstützung
	--tmp_dir          : Temporäres Verzeichnis, in dem die komprimierten Dateien und par2 gespeichert werden
	--rar_path         : RAR absoluter Dateipfad (externe Anwendung)
	--rar_size         : Größe der RAR-Bände in MB (0 bedeutet standardmäßig NO-Split)
	--rar_max          : Maximale Anzahl von Archivvolumen
	--par2_pct         : Par2-Redundanzprozentsatz (0 bedeutet standardmäßig KEINE Par2-Erzeugung)
	--par2_path        : Par2 absoluter Dateipfad (im Falle der Selbstkompilierung von ngPost)
	--pack             : Posts mit config PACK-Definition mit einer Teilmenge von (COMPRESS, GEN_NAME, GEN_PASS, GEN_PAR2) packen
	--compress         : Komprimieren von Daten mit RAR oder 7z
	--gen_par2         : par2 erzeugen (zur Verwendung mit --compress)
	--rar_name         : Geben Sie den RAR-Dateinamen an (zu verwenden mit --compress)
	--rar_pass         : Geben Sie das RAR-Passwort an (zu verwenden mit --compress)
	--gen_name         : Zufällige RAR-Namen generieren (zur Verwendung mit --compress)
	--gen_pass         : Zufälliges RAR-Passwort generieren (zur Verwendung mit --compress)
	--length_name      : length of the random RAR name (to be used with --gen_name), default: 17
	--length_pass      : length of the random RAR password (to be used with --gen_pass), default: 13
	--rar_no_root_folder: Root Ordner entfernen beim Komprimieren von Ordnern bei Nutzung von RAR

// you can provide servers in one string using -S and/or split the parameters for ONE SINGLE server (this will overwrite the configuration file)
	-S or --server     : NNTP-Server-Einstellungen im Format (<user>:<pass>@@@@)?<host>:<port>:<nbCons>:(no)?ssl
	-h or --host       : NNTP-Server-Hostname (oder IP)
	-P or --port       : NNTP-Server-Port
	-s or --ssl        : SSL verwenden
	-u or --user       : NNTP-Server-Benutzername
	-p or --pass       : NNTP-Server-Passwort
	-n or --connection : Anzahl der NNTP-Verbindungen

Beispiele:
  - mit Monitoring: ngPost.exe --monitor /data/folder1 --monitor /data/folder2 --auto_compress --rm_posted --disp_progress files
  - mit Autopost: ngPost.exe --auto /data/folder1 --auto /data/folder2 --compress --gen_par2 --gen_name --gen_pass --rar_size 42 --disp_progress files
  - with compression, filename obfuscation, random password and par2: ngPost.exe -i /tmp/file1 -i /tmp/folder1 -o /nzb/myPost.nzb --compress --gen_name --gen_pass --gen_par2
  - mit Konfigurationsdatei: ngPost.exe -c ~/.ngPost -m "password=qwerty42" -f ngPost@nowhere.com -i /tmp/file1 -i /tmp/file2 -i /tmp/folderToPost1 -i /tmp/folderToPost2
  - mit allen Parametern:  ngPost.exe -t 1 -m "password=qwerty42" -m "metaKey=someValue" -h news.newshosting.com -P 443 -s -u user -p pass -n 30 -f ngPost@nowhere.com  -g "alt.binaries.test,alt.binaries.test2" -a 64000 -i /tmp/folderToPost -o /tmp/folderToPost.nzb

Wenn Sie die Ausgabedatei (nzb-Datei) nicht angeben, erstellen wir sie im nzbPath mit dem Namen der ersten in der Befehlszeile angegebenen Datei oder des ersten Ordners.
Im zweiten Beispiel oben wäre also die nzb: /tmp/Datei1.nzb
"#;

const HELP_NL: &str = r#"ngPost is een CMD / GUI Usenet binaire poster ontwikkeld in C ++ 11 / Qt5:
Het is ontworpen om zo snel mogelijk te zijn en biedt alle belangrijke functies om gegevens gemakkelijk en veilig te posten.

Dit zijn de belangrijkste kenmerken en voordelen van ngPost:
    - comprimeer (met behulp van uw externe rar-binaire bestand) en genereer de par2 voordat u deze plaatst!
    - scan map (pen) en post elk bestand / elke map afzonderlijk nadat ze zijn ingepakt
    - monitor map (pen) om elk nieuw bestand / elke map afzonderlijk te posten nadat ze zijn gecomprimeerd
    - bestanden / mappen automatisch verwijderen zodra ze zijn gepost (alleen in de opdrachtregel met --auto of --monitor)
    - genereer de nzb
    - onzichtbare modus: volledige artikelverduistering, unieke functie waardoor alle artikelen volledig onherkenbaar zijn zonder de nzb
    - ...
voor meer details, zie https://github.com/mbruel/ngPost

Als je ngPost in je eigen taal wilt vertalen, neem dan contact met me op via Matthieu.Bruel@gmail.com

Syntax: ngPost.exe (options)* (-i <file or folder> | --auto <folder> | --monitor <folder>)+
	--help             : Help: syntax weergeven
	-v or --version    : app versie
	-c or --conf       : gebruik het configuratie bestand (indien niet opgegeven proberen we $ HOME / .ngPost te laden)
	--disp_progress    : cmd-voortgangsbalk weergeven: GEEN (standaard), BAR of BESTANDEN
	-d or --debug      : extra informatie weergeven
	--fulldebug        : volledige fout opsporings informatie weergeven
	-l or --lang       : Programma taal
	--check            : controleer nzb-bestand (of er artikelen beschikbaar zijn op Usenet) of https://github.com/mbruel/nzbCheck
	-q or --quiet      : stille modus (geen output op stdout)

// geautomatiseerde posts (scannen en / of monitoring)
	--auto             : check directory en post elk bestand / map afzonderlijk. Je moet --compress gebruiken, moet --gen_par2, --gen_name en --gen_pass toevoegen
	--monitor          : bewaak de map en plaats elk nieuw bestand / elke nieuwe map. U moet --compress gebruiken, moet --gen_par2, --gen_name en --gen_pass toevoegen
	--rm_posted        : verwijder bestand / map na het posten.  Bij deze optie moet u --auto of --monitor gebruiken.

// quick post (meerdere bestanden / mappen)
	-i or --input      : invoerbestand om te uploaden (enkel bestand of map), u kunt het meerdere keren gebruiken
	-o or --output     : uitvoer bestand pad (nzb)
	-x or --obfuscate  : versleutel de naam van je post (VOORZICHTIG je zult je post niet vinden als je het nzb-bestand verliest)
	-g or --groups     : nieuwsgroepen waar de bestanden moeten worden geplaatst (komma gescheiden zonder spatie)
	-m or --meta       : extra metagegevens in koptekst (meestal "wachtwoord = qwerty42")
	-f or --from       : poster-e-mail (willekeurig indien niet opgegeven)
	-a or --article_size: article size (default one: 716800)
	-z or --msg_id     : msg id signature, after the @ (default one: ngPost)
	-r or --retry      : number of time we retry to an Article that failed (default: 5)
	-t or --thread     : aantal Threads (de verbindingen worden onder hen verdeeld)
	--gen_from         : genereer een nieuwe willekeurige e-mail adres voor elk post (--auto of --monitor)

// voor compressie en par2-ondersteuning
	--tmp_dir          : Tijdelijke map waar de rar en par2 bestanden worden opgeslagen
	--rar_path         : RAR absoluut bestandspad (externe applicatie)
	--rar_size         : grootte in MB van de RAR-bestanden (0 betekent standaard GEEN splitsing)
	--rar_max          : maximum aantal archief volumes
	--par2_pct         : par2 redundantie percentage (0 betekent standaard GEEN par2 generatie)
	--par2_path        : par2 absoluut bestandspad (in het geval van zelfcompilatie van ngPost)
	--pack             : Verpak berichten met behulp van config PACK-definitie met een subset van (COMPRESS, GEN_NAME, GEN_PASS, GEN_PAR2)
	--compress         : comprimeer archieven met RAR of 7z
	--gen_par2         : par2 genereren (te gebruiken met --compress)
	--rar_name         : geef de RAR-bestandsnaam op (te gebruiken met --inpakken)
	--rar_pass         : geef het RAR-wachtwoord op (te gebruiken met --inpakken)
	--gen_name         : genereer willekeurige RAR-naam (te gebruiken met --compress)
	--gen_pass         : genereer een willekeurig RAR-wachtwoord (te gebruiken met --compress)
	--length_name      : length of the random RAR name (to be used with --gen_name), default: 17
	--length_pass      : length of the random RAR password (to be used with --gen_pass), default: 13
	--rar_no_root_folder: Verwijder de root (bovenliggende) map bij het comprimeren van mappen met RAR

// Je  kunt servers in één string aanbieden met -S en / of de parameters voor ÉÉN ENIGE server splitsen (dit zal het configuratiebestand overschrijven)
	-S or --server     : NNTP-server met de indeling (<user>:<pass>@@@)?<host>:<port>:<nbCons>:(no)?ssl
	-h or --host       : Hostnaam van NNTP-server (of IP)
	-P or --port       : NNTP server poort
	-s or --ssl        : gebruik SSL
	-u or --user       : NNTP server gebruikersnaam
	-p or --pass       : NNTP server wachtwoord
	-n or --connection : aantal of NNTP verbindingen

Voorbeelden:
  - met monitoring: ngPost.exe --monitor /data/folder1 --monitor /data/folder2 --auto_compress --rm_posted --disp_progress files
  - met auto post: ngPost.exe --auto /data/folder1 --auto /data/folder2 --compress --gen_par2 --gen_name --gen_pass --rar_size 42 --disp_progress files
  - met compressie, versleuteling van de bestandsnaam, willekeurig wachtwoord en par2: ngPost.exe -i /tmp/file1 -i /tmp/folder1 -o /nzb/myPost.nzb --compress --gen_name --gen_pass --gen_par2
  - met configuratie bestand: ngPost.exe -c ~/.ngPost -m "password=qwerty42" -f ngPost@nowhere.com -i /tmp/file1 -i /tmp/file2 -i /tmp/folderToPost1 -i /tmp/folderToPost2
  - met alle parameters:  ngPost.exe -t 1 -m "password=qwerty42" -m "metaKey=someValue" -h news.newshosting.com -P 443 -s -u user -p pass -n 30 -f ngPost@nowhere.com  -g "alt.binaries.test,alt.binaries.test2" -a 64000 -i /tmp/folderToPost -o /tmp/folderToPost.nzb

Als u het uitvoerbestand (nzb-bestand) niet opgeeft, maken we het in het nzb pad met de naam van het eerste bestand of de eerste map op de opdrachtregel.
dus in het tweede voorbeeld hierboven zou de nzb zijn: /tmp/file1.nzb
"#;

const HELP_PT: &str = r#"ngPost é um CMD/GUI postador binário de Usenet desenvolvido em C++11/Qt5:
Ele foi projetado para ser o mais rápido possível e oferecer todos os principais recursos para postar dados com facilidade e segurança.

Aqui estão os principais recursos e vantagens do ngPost:
    - comprima (usando seu binário rar externo) e gere o par2 antes de postar!
    - escaneie as pastas e publique cada arquivo/pasta individualmente após compactá-las
    - monitore pastas para postar cada novo arquivo/pasta individualmente após compactá-los
    - delete arquivos/pastas automaticamente uma vez postados (somente através de linha de comando com --auto ou --monitor)
    - gere o nzb
    - modo invisível: ofuscação completa do artigo, recurso exclusivo que torna todos os artigos completamente irreconhecíveis sem o nzb
    - ...
para obter mais detalhes, consulte https://github.com/mbruel/ngPost

Se você gostaria de traduzir ngPost em seu idioma, é fácil, por favor, entre em contato comigo em Matthieu.Bruel@gmail.com

Sintaxe: ngPost.exe (options)* (-i <file or folder> | --auto <folder> | --monitor <folder>)+
	--help             : Ajuda: sintaxe de exibição
	-v or --version    : versão do aplicativo
	-c or --conf       : usar arquivo de configuração (se não fornecido, nós tentaremos carregar de $HOME/.ngPost)
	--disp_progress    : exibir bara de progresso do comando de linha: NONE (padrão), BAR or FILES
	-d or --debug      : exibir informação extra
	--fulldebug        : exibir informação de depuração completa
	-l or --lang       : idioma da aplicação
	--check            : verifique arquivo nzb (se há artigos disponíveis na Usenet) acesse https://github.com/mbruel/nzbCheck
	-q or --quiet      : modo silencioso (sem output em STDOUT)

// postagem automatizada (escaneamento e/ou monitoramento)
	--auto             : analise o diretório e poste cada arquivo/pasta separadamente. Você deve usar -compress, deve add --gen_par2, --gen_name e --gen_pass
	--monitor          : monitore o diretório e poste cada arquivo novo/pasta. Você deve usar --compress, deve add --gen_par2, --gen_name e --gen_pass
	--rm_posted        : delete o arquivo/pasta uma vez postados. Você deve usar --auto ou --monitor com essa opção.

// postagem rápida (muitos arquivos/pastas)
	-i or --input      : arquivo de entrada para upload (arquivo ou diretório único), você pode usá-lo várias vezes
	-o or --output     : caminho do arquivo de saída (nzb)
	-x or --obfuscate  : ofuscar os assuntos dos artigos (CUIDADO, você não encontrará sua postagem se perder o arquivo nzb)
	-g or --groups     : newsgroups onde postar os arquivos (separados por vírgula sem espaço)
	-m or --meta       : metadados extras no cabeçalho (normalmente "senha = qwerty42")
	-f or --from       : email do postador (aleatório se não for fornecido)
	-a or --article_size: article size (default one: 716800)
	-z or --msg_id     : msg id signature, after the @ (default one: ngPost)
	-r or --retry      : number of time we retry to an Article that failed (default: 5)
	-t or --thread     : número de Tópicos (as conexões serão distribuídas entre eles)
	--gen_from         : gerar um email aleiatório para cada Postagem (--auto ou --monitor)

// para compressão e suporte par2
	--tmp_dir          : pasta temporária onde os arquivos compactados e os par2 serão armazenados
	--rar_path         : caminho do arquivo absoluto RAR (aplicação externa)
	--rar_size         : tamanho em MB dos voldumes RAR (0 por padrão significa SEM divisão)
	--rar_max          : número máximo dos volumes de arquivos
	--par2_pct         : porcentagem de redundância do par2 (0 por padrão significa SEM geração de par2)
	--par2_path        : caminho absoluto do arquivo par2 (no caso de auto compilação do ngPost)
	--pack             : Compacte postagens usando a definição de configuração PACK com um subconjunto (COMPRESS, GEN_NAME, GEN_PASS, GEN_PAR2)
	--compress         : comprima entradas usando RAR ou 7z
	--gen_par2         : gerar par2 (para ser usado com --compress)
	--rar_name         : forneça o nome do arquivo RAR (para ser usado com --compress)
	--rar_pass         : forneça a senha do RAR (para ser usado com --compress)
	--gen_name         : gerar nome do RAR aleatório (para ser usado com --compress)
	--gen_pass         : gerar senha do RAR aleatória (para ser usado com --compress)
	--length_name      : length of the random RAR name (to be used with --gen_name), default: 17
	--length_pass      : length of the random RAR password (to be used with --gen_pass), default: 13
	--rar_no_root_folder: Remova a pasta raiz (pai) ao compactar pastas usando o RAR

// você pode fornecer servidores em uma linha usando -S e/ou dividir os parâmetros para UM ÚNICO servidor (isso irá sobrescrever o arquivo de configuração)
	-S or --server     : O servidor NNTP segue o formato (<user>:<pass>@@@)?<host>:<port>:<nbCons>:(no)?ssl
	-h or --host       : servidor NNTP hostname (ou IP)
	-P or --port       : porta do servidor NNTP
	-s or --ssl        : usar SSL
	-u or --user       : nome de usuário servidor NNTP
	-p or --pass       : senha servidor NNTP
	-n or --connection : número de conexões NNTP

Exemplos:
  - com monitoramento: ngPost.exe --monitor /data/folder1 --monitor /data/folder2 --auto_compress --rm_posted --disp_progress files
  - com postagem automática: ngPost.exe --auto /data/folder1 --auto /data/folder2 --compress --gen_par2 --gen_name --gen_pass --rar_size 42 --disp_progress files
  - com compressão, nome do arquivo ofuscação, senha aleatória e par2: ngPost.exe -i /tmp/file1 -i /tmp/folder1 -o /nzb/myPost.nzb --compress --gen_name --gen_pass --gen_par2
  - com arquivo de configuração: ngPost.exe -c ~/.ngPost -m "password=qwerty42" -f ngPost@nowhere.com -i /tmp/file1 -i /tmp/file2 -i /tmp/folderToPost1 -i /tmp/folderToPost2
  - com todos os parâmetros:  ngPost.exe -t 1 -m "password=qwerty42" -m "metaKey=someValue" -h news.newshosting.com -P 443 -s -u user -p pass -n 30 -f ngPost@nowhere.com  -g "alt.binaries.test,alt.binaries.test2" -a 64000 -i /tmp/folderToPost -o /tmp/folderToPost.nzb

se você não fornecer o arquivo de saída (arquivo nzb), nós iremos criar no Caminhonzb, com o nome do primeiro arquivo ou pasta informada na linha de comando.
portanto, no segundo exemplo acima, o nzb seria: /tmp/file1.nzb
"#;

/// Chinese help exactly as the original emits it: its console codec cannot
/// represent Chinese characters, so every one of them arrives as a question mark.
const HELP_ZH: &str = r#"ngPost ????C++11/Qt??????/?????????????????:
??????????????????????????????????????????.

???ngPost????????:
    - ??(????rar?????)???????par2??!
    - ??????????????????/???
    - ????????????/??????????
    - ?????????/???(??????????--auto?--monitor)
    - ??nzb??
    - ????:?????,?????????????????nzb??????????
    - ...
???????,????https://github.com/mbruel/ngPost

??????ngPost?????????,????,???????????:  Matthieu.Bruel@gmail.com

??: ngPost.exe (options)* (-i <file or folder> | --auto <folder> | --monitor <folder>)+
	--help             : ??:????
	-v or --version    : ????
	-c or --conf       : ??????(??????,?????$HOME/.ngPost)
	--disp_progress    : ????????: ?(??),???????
	-d or --debug      : ??????
	--fulldebug        : ?????????
	-l or --lang       : ????
	--check            : ??nzb??(???????Usenet?) ?? https://github.com/mbruel/nzbCheck
	-q or --quiet      : ????(???????????)

// ????(???/????)
	--auto             : ?????????????/?????????--compress,??????--gen_par2, --gen_name and --gen_pass
	--monitor          : ????????????/?????????--compress,??????--gen_par2, --gen_name and --gen_pass
	--rm_posted        : ???????/????????????????--auto ?? --monitor?

// ????(????/???)
	-i or --input      : ????????(???????),??????
	-o or --output     : ??????(nzb)
	-x or --obfuscate  : ???????(??!??nzb??????????????)
	-g or --groups     : ???????????(??????,???????)
	-m or --meta       : ?????????(??"password=qwerty42")
	-f or --from       : ???????(???????????????????????????)
	-a or --article_size: article size (default one: 716800)
	-z or --msg_id     : msg id signature, after the @ (default one: ngPost)
	-r or --retry      : number of time we retry to an Article that failed (default: 5)
	-t or --thread     : ???(?????????)
	--gen_from         : ?????????????????(??--auto?--monitor??)

// ????par2??????
	--tmp_dir          : ????????par2????????
	--rar_path         : RAR??????(??????)
	--rar_size         : RAR????(?MB???)(??0??????)
	--rar_max          : ????????
	--par2_pct         : par2?????(??0????par2??)
	--par2_path        : par2??????(ngPost???????)
	--pack             : ?????PACK????????(COMPRESS, GEN_NAME, GEN_PASS, GEN_PAR2)?????
	--compress         : ??RAR??7z???????/???
	--gen_par2         : ??par2??(????--compress??)
	--rar_name         : ??RAR???(????--compress??)
	--rar_pass         : ??RAR??(????--compress??)
	--gen_name         : ????RAR???(????--compress??)
	--gen_pass         : ????RAR??(????--compress??)
	--length_name      : length of the random RAR name (to be used with --gen_name), default: 17
	--length_pass      : length of the random RAR password (to be used with --gen_pass), default: 13
	--rar_no_root_folder: ??RAR?????????(?)???

// ??????? -S ?????????????/??????????????(??????????????)
	-S or --server     : NNTP???????? (<user>:<pass>@@@)?<host>:<port>:<nbCons>:(no)?ssl
	-h or --host       : NNTP??????(??IP??)
	-P or --port       : NNTP?????
	-s or --ssl        : ??SSL
	-u or --user       : NNTP??????
	-p or --pass       : NNTP?????
	-n or --connection : NNTP???

??:
  - ??????: ngPost.exe --monitor /data/folder1 --monitor /data/folder2 --auto_compress --rm_posted --disp_progress files
  - ????????: ngPost.exe --auto /data/folder1 --auto /data/folder2 --compress --gen_par2 --gen_name --gen_pass --rar_size 42 --disp_progress files
  - ????,?????,?????????par2??: ngPost.exe -i /tmp/file1 -i /tmp/folder1 -o /nzb/myPost.nzb --compress --gen_name --gen_pass --gen_par2
  - ??????: ngPost.exe -c ~/.ngPost -m "password=qwerty42" -f ngPost@nowhere.com -i /tmp/file1 -i /tmp/file2 -i /tmp/folderToPost1 -i /tmp/folderToPost2
  - ??????:  ngPost.exe -t 1 -m "password=qwerty42" -m "metaKey=someValue" -h news.newshosting.com -P 443 -s -u user -p pass -n 30 -f ngPost@nowhere.com  -g "alt.binaries.test,alt.binaries.test2" -a 64000 -i /tmp/folderToPost -o /tmp/folderToPost.nzb

??????????(nzb??),????nzbPath???????????????????????
??,??????????,nzb???: /tmp/file1.nzb
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_help_is_byte_identical_to_cli() {
        assert_eq!(help("x.exe", Lang::En), crate::cli::help("x.exe"));
    }

    #[test]
    fn french_help_is_translated_and_uses_exe_name() {
        let h = help("mypost", Lang::Fr);
        assert!(h.contains("Erreur") || h.contains("Syntaxe"));
        assert!(h.contains(
            "Voici la liste des principales fonctionnalités et atouts de ngPost:"
        ));
        assert!(h.contains("Syntaxe: mypost (options)*"));
        assert!(!h.contains("ngPost.exe"));
        assert!(h.contains("é") && h.contains("ç"));
    }

    #[test]
    fn every_translated_help_substitutes_the_exe_name() {
        for lang in [Lang::Fr, Lang::Es, Lang::De, Lang::Nl, Lang::Pt] {
            let h = help("mypost", lang);
            assert!(
                h.contains("Syntaxe: mypost")
                    || h.contains("Sintaxis: mypost")
                    || h.contains("Syntax: mypost")
                    || h.contains("Sintaxe: mypost")
                    || h.contains("Syntaxis: mypost"),
                "{:?}",
                lang
            );
            assert!(!h.contains("ngPost.exe"), "{:?}", lang);
        }
    }

    #[test]
    fn zh_help_is_the_captured_mangled_output() {
        let h = help("x.exe", Lang::Zh);
        assert!(h.starts_with("ngPost ????"), "{:?}", &h[..20]);
        assert!(h.contains("x.exe"));
    }

    #[test]
    fn from_code_maps_known_and_unknown() {
        assert_eq!(from_code("fr"), Lang::Fr);
        assert_eq!(from_code(" FR "), Lang::Fr);
        assert_eq!(from_code("de"), Lang::De);
        assert_eq!(from_code("nope"), Lang::En);
        assert_eq!(from_code("").code(), "en");
    }

    #[test]
    fn translated_messages() {
        assert_eq!(
            tr(Lang::Fr, Msg::SyntaxErrorNoInput),
            "Erreur de syntaxe: il faut au moins un fichier ou dossier d'entrée avec une des options -i, --auto ou --monitor"
        );
        assert!(tr(Lang::De, Msg::SyntaxErrorNoInput).starts_with("Syntaxfehler:"));
        // untranslated in the original: English for every language
        for lang in [Lang::En, Lang::Fr, Lang::De, Lang::Es, Lang::Nl, Lang::Pt, Lang::Zh] {
            assert_eq!(tr(lang, Msg::ListOptionsHint),
                "To list the available options use: ngPost --help");
            assert_eq!(tr(lang, Msg::MissingValueAfter),
                "Error syntax: Missing value after '<opt>'.");
            // no capture exists: English fallback
            assert_eq!(tr(lang, Msg::NoGroups),
                "No newsgroups provided (use -g or GROUPS in the config)");
        }
        // English keeps this port's wording; translations come from the capture
        assert_eq!(tr(Lang::En, Msg::NoServer),
            "Error: there are no NntpConnection...");
        assert_eq!(tr(Lang::Fr, Msg::NoServer), "Erreur: il ny a pas de connexion Nntp...");
        assert!(tr(Lang::Nl, Msg::InputFileNotReadable).contains("{path}"));
    }
}
