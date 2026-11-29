//! Language list and in-memory translations for the visual menu.
//!
//! The bitmap font is intentionally unchanged. Languages that cannot be drawn with the supplied
//! ASCII atlas fall back to English strings instead of rendering broken glyphs.

/// One selectable language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LanguageEntry {
    /// Locale code.
    pub code: &'static str,
    /// English display name.
    pub name: &'static str,
    /// Native display name, or the English name when the font cannot render it.
    pub native: &'static str,
}

/// Languages offered by the language screen.
pub const LANGUAGES: &[LanguageEntry] = &[
    LanguageEntry {
        code: "af_za",
        name: "Afrikaans",
        native: "Afrikaans",
    },
    LanguageEntry {
        code: "ar_sa",
        name: "Arabic",
        native: "Arabic",
    },
    LanguageEntry {
        code: "ast_es",
        name: "Asturian",
        native: "Asturianu",
    },
    LanguageEntry {
        code: "az_az",
        name: "Azerbaijani",
        native: "Azərbaycanca",
    },
    LanguageEntry {
        code: "ba_ru",
        name: "Bashkir",
        native: "Bashkir",
    },
    LanguageEntry {
        code: "be_by",
        name: "Belarusian",
        native: "Belarusian",
    },
    LanguageEntry {
        code: "bg_bg",
        name: "Bulgarian",
        native: "Bulgarian",
    },
    LanguageEntry {
        code: "bs_ba",
        name: "Bosnian",
        native: "Bosanski",
    },
    LanguageEntry {
        code: "ca_es",
        name: "Catalan",
        native: "Català",
    },
    LanguageEntry {
        code: "cs_cz",
        name: "Czech",
        native: "Čeština",
    },
    LanguageEntry {
        code: "cy_gb",
        name: "Welsh",
        native: "Cymraeg",
    },
    LanguageEntry {
        code: "da_dk",
        name: "Danish",
        native: "Dansk",
    },
    LanguageEntry {
        code: "de_de",
        name: "German",
        native: "Deutsch",
    },
    LanguageEntry {
        code: "el_gr",
        name: "Greek",
        native: "Greek",
    },
    LanguageEntry {
        code: "en_au",
        name: "English (Australia)",
        native: "English (Australia)",
    },
    LanguageEntry {
        code: "en_ca",
        name: "English (Canada)",
        native: "English (Canada)",
    },
    LanguageEntry {
        code: "en_gb",
        name: "English (United Kingdom)",
        native: "English (United Kingdom)",
    },
    LanguageEntry {
        code: "en_nz",
        name: "English (New Zealand)",
        native: "English (New Zealand)",
    },
    LanguageEntry {
        code: "en_us",
        name: "English (United States)",
        native: "English (United States)",
    },
    LanguageEntry {
        code: "es_ar",
        name: "Spanish (Argentina)",
        native: "Español (Argentina)",
    },
    LanguageEntry {
        code: "es_es",
        name: "Spanish (Spain)",
        native: "Español (España)",
    },
    LanguageEntry {
        code: "es_mx",
        name: "Spanish (Mexico)",
        native: "Español (México)",
    },
    LanguageEntry {
        code: "et_ee",
        name: "Estonian",
        native: "Eesti",
    },
    LanguageEntry {
        code: "eu_es",
        name: "Basque",
        native: "Euskara",
    },
    LanguageEntry {
        code: "fi_fi",
        name: "Finnish",
        native: "Suomi",
    },
    LanguageEntry {
        code: "fil_ph",
        name: "Filipino",
        native: "Filipino",
    },
    LanguageEntry {
        code: "fr_ca",
        name: "French (Canada)",
        native: "Français (Canada)",
    },
    LanguageEntry {
        code: "fr_fr",
        name: "French (France)",
        native: "Français (France)",
    },
    LanguageEntry {
        code: "ga_ie",
        name: "Irish",
        native: "Gaeilge",
    },
    LanguageEntry {
        code: "gd_gb",
        name: "Scottish Gaelic",
        native: "Gàidhlig",
    },
    LanguageEntry {
        code: "gl_es",
        name: "Galician",
        native: "Galego",
    },
    LanguageEntry {
        code: "he_il",
        name: "Hebrew",
        native: "Hebrew",
    },
    LanguageEntry {
        code: "hi_in",
        name: "Hindi",
        native: "Hindi",
    },
    LanguageEntry {
        code: "hr_hr",
        name: "Croatian",
        native: "Hrvatski",
    },
    LanguageEntry {
        code: "hu_hu",
        name: "Hungarian",
        native: "Magyar",
    },
    LanguageEntry {
        code: "id_id",
        name: "Indonesian",
        native: "Indonesia",
    },
    LanguageEntry {
        code: "is_is",
        name: "Icelandic",
        native: "Íslenska",
    },
    LanguageEntry {
        code: "it_it",
        name: "Italian",
        native: "Italiano",
    },
    LanguageEntry {
        code: "ja_jp",
        name: "Japanese",
        native: "Japanese",
    },
    LanguageEntry {
        code: "ka_ge",
        name: "Georgian",
        native: "Georgian",
    },
    LanguageEntry {
        code: "ko_kr",
        name: "Korean",
        native: "Korean",
    },
    LanguageEntry {
        code: "lt_lt",
        name: "Lithuanian",
        native: "Lietuvių",
    },
    LanguageEntry {
        code: "lv_lv",
        name: "Latvian",
        native: "Latviešu",
    },
    LanguageEntry {
        code: "mk_mk",
        name: "Macedonian",
        native: "Macedonian",
    },
    LanguageEntry {
        code: "ms_my",
        name: "Malay",
        native: "Melayu",
    },
    LanguageEntry {
        code: "nb_no",
        name: "Norwegian Bokmål",
        native: "Norsk bokmål",
    },
    LanguageEntry {
        code: "ne_np",
        name: "Nepali",
        native: "Nepali",
    },
    LanguageEntry {
        code: "nl_nl",
        name: "Dutch",
        native: "Nederlands",
    },
    LanguageEntry {
        code: "nn_no",
        name: "Norwegian Nynorsk",
        native: "Norsk nynorsk",
    },
    LanguageEntry {
        code: "pl_pl",
        name: "Polish",
        native: "Polski",
    },
    LanguageEntry {
        code: "pt_br",
        name: "Portuguese (Brazil)",
        native: "Português (Brasil)",
    },
    LanguageEntry {
        code: "pt_pt",
        name: "Portuguese (Portugal)",
        native: "Português (Portugal)",
    },
    LanguageEntry {
        code: "ro_ro",
        name: "Romanian",
        native: "Română",
    },
    LanguageEntry {
        code: "ru_ru",
        name: "Russian",
        native: "Russian",
    },
    LanguageEntry {
        code: "sk_sk",
        name: "Slovak",
        native: "Slovenčina",
    },
    LanguageEntry {
        code: "sl_si",
        name: "Slovenian",
        native: "Slovenščina",
    },
    LanguageEntry {
        code: "sq_al",
        name: "Albanian",
        native: "Shqip",
    },
    LanguageEntry {
        code: "sr_sp",
        name: "Serbian",
        native: "Serbian",
    },
    LanguageEntry {
        code: "sv_se",
        name: "Swedish",
        native: "Svenska",
    },
    LanguageEntry {
        code: "sw_ke",
        name: "Swahili",
        native: "Kiswahili",
    },
    LanguageEntry {
        code: "th_th",
        name: "Thai",
        native: "Thai",
    },
    LanguageEntry {
        code: "tr_tr",
        name: "Turkish",
        native: "Türkçe",
    },
    LanguageEntry {
        code: "uk_ua",
        name: "Ukrainian",
        native: "Ukrainian",
    },
    LanguageEntry {
        code: "vi_vn",
        name: "Vietnamese",
        native: "Vietnamese",
    },
    LanguageEntry {
        code: "zh_cn",
        name: "Chinese (Simplified)",
        native: "Chinese (Simplified)",
    },
    LanguageEntry {
        code: "zh_tw",
        name: "Chinese (Traditional)",
        native: "Chinese (Traditional)",
    },
    LanguageEntry {
        code: "zu_za",
        name: "Zulu",
        native: "isiZulu",
    },
    LanguageEntry {
        code: "br_fr",
        name: "Breton",
        native: "Brezhoneg",
    },
    LanguageEntry {
        code: "brh",
        name: "Bruh",
        native: "Bruh",
    },
    LanguageEntry {
        code: "fa_ir",
        name: "Persian",
        native: "Persian",
    },
    LanguageEntry {
        code: "fo_fo",
        name: "Faroese",
        native: "Faroese",
    },
    LanguageEntry {
        code: "fy_nl",
        name: "Frisian",
        native: "Frysk",
    },
    LanguageEntry {
        code: "hy_am",
        name: "Armenian",
        native: "Armenian",
    },
    LanguageEntry {
        code: "jv_id",
        name: "Javanese",
        native: "Javanese",
    },
    LanguageEntry {
        code: "kk_kz",
        name: "Kazakh",
        native: "Kazakh",
    },
    LanguageEntry {
        code: "km_kh",
        name: "Khmer",
        native: "Khmer",
    },
    LanguageEntry {
        code: "kn_in",
        name: "Kannada",
        native: "Kannada",
    },
    LanguageEntry {
        code: "ku_tr",
        name: "Kurdish",
        native: "Kurdish",
    },
    LanguageEntry {
        code: "ky_kg",
        name: "Kyrgyz",
        native: "Kyrgyz",
    },
    LanguageEntry {
        code: "la_la",
        name: "Latin",
        native: "Latina",
    },
    LanguageEntry {
        code: "lb_lu",
        name: "Luxembourgish",
        native: "Luxembourgish",
    },
    LanguageEntry {
        code: "lo_la",
        name: "Lao",
        native: "Lao",
    },
    LanguageEntry {
        code: "mg_mg",
        name: "Malagasy",
        native: "Malagasy",
    },
    LanguageEntry {
        code: "ml_in",
        name: "Malayalam",
        native: "Malayalam",
    },
    LanguageEntry {
        code: "mn_mz",
        name: "Mongolian",
        native: "Mongolian",
    },
    LanguageEntry {
        code: "mr_in",
        name: "Marathi",
        native: "Marathi",
    },
    LanguageEntry {
        code: "mt_mt",
        name: "Maltese",
        native: "Malti",
    },
    LanguageEntry {
        code: "my_mm",
        name: "Burmese",
        native: "Burmese",
    },
    LanguageEntry {
        code: "pa_in",
        name: "Punjabi",
        native: "Punjabi",
    },
    LanguageEntry {
        code: "ta_in",
        name: "Tamil",
        native: "Tamil",
    },
    LanguageEntry {
        code: "te_in",
        name: "Telugu",
        native: "Telugu",
    },
    LanguageEntry {
        code: "ur_pk",
        name: "Urdu",
        native: "Urdu",
    },
    LanguageEntry {
        code: "uz_uz",
        name: "Uzbek",
        native: "Uzbek",
    },
];

/// Index of the default language.
pub fn default_index() -> usize {
    LANGUAGES
        .iter()
        .position(|entry| entry.code == "en_us")
        .unwrap_or(0)
}

/// Locale code for a language index.
pub fn code(index: usize) -> &'static str {
    LANGUAGES[index.min(LANGUAGES.len() - 1)].code
}

/// Translate one UI key into the selected language.
pub fn translate(index: usize, key: &'static str) -> &'static str {
    let code = code(index);
    let entries: &[(&str, &str)] = match code {
        "de_de" => &[
            ("Singleplayer", "Einzelspieler"),
            ("Multiplayer", "Mehrspieler"),
            ("Minecraft Realms", "Minecraft Realms"),
            ("Options...", "Optionen..."),
            ("Quit Game", "Spiel beenden"),
            ("Play Multiplayer", "Mehrspieler starten"),
            ("Back", "Zurück"),
            ("Done", "Fertig"),
            ("Cancel", "Abbrechen"),
            ("Create New World", "Neue Welt erstellen"),
            ("World Name", "Weltname"),
            ("Game", "Spiel"),
            ("World", "Welt"),
            ("More", "Mehr"),
            ("Game Mode", "Spielmodus"),
            ("Difficulty", "Schwierigkeit"),
            ("Allow Commands", "Befehle erlauben"),
            ("World Type", "Welttyp"),
            ("Customize", "Anpassen"),
            ("Seed for the world generator", "Seed für den Weltgenerator"),
            (
                "Leave blank for a random seed",
                "Leer lassen für zufälligen Seed",
            ),
            ("Generate Structures", "Strukturen generieren"),
            ("Bonus Chest", "Bonus-Truhe"),
            ("Game Rules", "Spielregeln"),
            ("Experiments", "Experimente"),
            ("Data Packs", "Datenpakete"),
            (
                "Scanning for games on your local network",
                "Suche nach Spielen im lokalen Netzwerk",
            ),
            ("Join Server", "Server beitreten"),
            ("Direct Connection", "Direkte Verbindung"),
            ("Add Server", "Server hinzufügen"),
            ("Edit", "Bearbeiten"),
            ("Delete", "Löschen"),
            ("Refresh", "Aktualisieren"),
            ("Language", "Sprache"),
            ("Language...", "Sprache..."),
            ("Video Settings...", "Videoeinstellungen..."),
            ("Controls...", "Steuerung..."),
            ("Accessibility Settings...", "Barrierefreiheit..."),
            ("Visual-only settings", "Nur visuelle Einstellungen"),
        ],
        "es_es" | "es_ar" | "es_mx" => &[
            ("Singleplayer", "Un jugador"),
            ("Multiplayer", "Multijugador"),
            ("Minecraft Realms", "Minecraft Realms"),
            ("Options...", "Opciones..."),
            ("Quit Game", "Salir del juego"),
            ("Play Multiplayer", "Jugar en multijugador"),
            ("Back", "Atrás"),
            ("Done", "Hecho"),
            ("Cancel", "Cancelar"),
            ("Create New World", "Crear un mundo nuevo"),
            ("World Name", "Nombre del mundo"),
            ("Game", "Juego"),
            ("World", "Mundo"),
            ("More", "Más"),
            ("Game Mode", "Modo de juego"),
            ("Difficulty", "Dificultad"),
            ("Allow Commands", "Permitir comandos"),
            ("World Type", "Tipo de mundo"),
            ("Customize", "Personalizar"),
            (
                "Seed for the world generator",
                "Semilla para el generador de mundo",
            ),
            (
                "Leave blank for a random seed",
                "Déjalo en blanco para una semilla aleatoria",
            ),
            ("Generate Structures", "Generar estructuras"),
            ("Bonus Chest", "Cofre de bonificación"),
            ("Game Rules", "Reglas del juego"),
            ("Experiments", "Experimentos"),
            ("Data Packs", "Paquetes de datos"),
            (
                "Scanning for games on your local network",
                "Buscando juegos en tu red local",
            ),
            ("Join Server", "Unirse al servidor"),
            ("Direct Connection", "Conexión directa"),
            ("Add Server", "Añadir servidor"),
            ("Edit", "Editar"),
            ("Delete", "Eliminar"),
            ("Refresh", "Actualizar"),
            ("Language", "Idioma"),
            ("Language...", "Idioma..."),
            ("Video Settings...", "Ajustes de vídeo..."),
            ("Controls...", "Controles..."),
            ("Accessibility Settings...", "Ajustes de accesibilidad..."),
        ],
        "fr_fr" | "fr_ca" => &[
            ("Singleplayer", "Solo"),
            ("Multiplayer", "Multijoueur"),
            ("Minecraft Realms", "Minecraft Realms"),
            ("Options...", "Options..."),
            ("Quit Game", "Quitter le jeu"),
            ("Play Multiplayer", "Jouer en multijoueur"),
            ("Back", "Retour"),
            ("Done", "Terminé"),
            ("Cancel", "Annuler"),
            ("Create New World", "Créer un nouveau monde"),
            ("World Name", "Nom du monde"),
            ("Game", "Jeu"),
            ("World", "Monde"),
            ("More", "Plus"),
            ("Game Mode", "Mode de jeu"),
            ("Difficulty", "Difficulté"),
            ("Allow Commands", "Autoriser les commandes"),
            ("World Type", "Type de monde"),
            ("Customize", "Personnaliser"),
            (
                "Seed for the world generator",
                "Graine pour le générateur de monde",
            ),
            (
                "Leave blank for a random seed",
                "Laissez vide pour une graine aléatoire",
            ),
            ("Generate Structures", "Générer des structures"),
            ("Bonus Chest", "Coffre de départ"),
            ("Game Rules", "Règles du jeu"),
            ("Experiments", "Expériences"),
            ("Data Packs", "Packs de données"),
            (
                "Scanning for games on your local network",
                "Recherche de jeux sur votre réseau local",
            ),
            ("Join Server", "Rejoindre le serveur"),
            ("Direct Connection", "Connexion directe"),
            ("Add Server", "Ajouter un serveur"),
            ("Edit", "Modifier"),
            ("Delete", "Supprimer"),
            ("Refresh", "Actualiser"),
            ("Language", "Langue"),
            ("Language...", "Langue..."),
            ("Video Settings...", "Paramètres vidéo..."),
            ("Controls...", "Commandes..."),
            ("Accessibility Settings...", "Paramètres d'accessibilité..."),
        ],
        "it_it" => &[
            ("Singleplayer", "Giocatore singolo"),
            ("Multiplayer", "Multigiocatore"),
            ("Options...", "Opzioni..."),
            ("Quit Game", "Esci dal gioco"),
            ("Back", "Indietro"),
            ("Done", "Fine"),
            ("Cancel", "Annulla"),
            ("Create New World", "Crea nuovo mondo"),
            ("World Name", "Nome mondo"),
            ("Game", "Gioco"),
            ("World", "Mondo"),
            ("More", "Altro"),
            ("Game Mode", "Modalità di gioco"),
            ("Difficulty", "Difficoltà"),
            ("Allow Commands", "Consenti comandi"),
            ("World Type", "Tipo di mondo"),
            ("Customize", "Personalizza"),
            ("Generate Structures", "Genera strutture"),
            ("Bonus Chest", "Forziere bonus"),
            ("Language", "Lingua"),
            ("Language...", "Lingua..."),
            ("Refresh", "Aggiorna"),
        ],
        "nl_nl" => &[
            ("Singleplayer", "Singleplayer"),
            ("Multiplayer", "Multiplayer"),
            ("Options...", "Opties..."),
            ("Quit Game", "Spel afsluiten"),
            ("Back", "Terug"),
            ("Done", "Gereed"),
            ("Cancel", "Annuleren"),
            ("Create New World", "Nieuwe wereld maken"),
            ("World Name", "Wereldnaam"),
            ("Game", "Spel"),
            ("World", "Wereld"),
            ("More", "Meer"),
            ("Game Mode", "Spelmodus"),
            ("Difficulty", "Moeilijkheid"),
            ("Allow Commands", "Commando's toestaan"),
            ("World Type", "Wereldtype"),
            ("Customize", "Aanpassen"),
            ("Generate Structures", "Structuren genereren"),
            ("Bonus Chest", "Bonuschest"),
            ("Language", "Taal"),
            ("Language...", "Taal..."),
            ("Refresh", "Vernieuwen"),
        ],
        "pt_br" => &[
            ("Singleplayer", "Um jogador"),
            ("Multiplayer", "Multijogador"),
            ("Options...", "Opções..."),
            ("Quit Game", "Sair do jogo"),
            ("Back", "Voltar"),
            ("Done", "Concluir"),
            ("Cancel", "Cancelar"),
            ("Create New World", "Criar novo mundo"),
            ("World Name", "Nome do mundo"),
            ("Game", "Jogo"),
            ("World", "Mundo"),
            ("More", "Mais"),
            ("Game Mode", "Modo de jogo"),
            ("Difficulty", "Dificuldade"),
            ("Allow Commands", "Permitir comandos"),
            ("World Type", "Tipo de mundo"),
            ("Customize", "Personalizar"),
            ("Generate Structures", "Gerar estruturas"),
            ("Bonus Chest", "Baú de bônus"),
            ("Language", "Idioma"),
            ("Language...", "Idioma..."),
            ("Refresh", "Atualizar"),
        ],
        "sv_se" => &[
            ("Singleplayer", "Enspelarläge"),
            ("Multiplayer", "Flera spelare"),
            ("Options...", "Inställningar..."),
            ("Quit Game", "Avsluta spelet"),
            ("Back", "Tillbaka"),
            ("Done", "Klart"),
            ("Cancel", "Avbryt"),
            ("Create New World", "Skapa ny värld"),
            ("World Name", "Världsnamn"),
            ("Game", "Spel"),
            ("World", "Värld"),
            ("More", "Mer"),
            ("Game Mode", "Spelläge"),
            ("Difficulty", "Svårighetsgrad"),
            ("Allow Commands", "Tillåt kommandon"),
            ("World Type", "Världstyp"),
            ("Customize", "Anpassa"),
            ("Generate Structures", "Generera strukturer"),
            ("Bonus Chest", "Bonus-kista"),
            ("Language", "Språk"),
            ("Language...", "Språk..."),
            ("Refresh", "Uppdatera"),
        ],
        "pl_pl" => &[
            ("Singleplayer", "Gra jednoosobowa"),
            ("Multiplayer", "Gra wieloosobowa"),
            ("Options...", "Opcje..."),
            ("Quit Game", "Wyjdź z gry"),
            ("Back", "Wstecz"),
            ("Done", "Gotowe"),
            ("Cancel", "Anuluj"),
            ("Create New World", "Utwórz nowy świat"),
            ("World Name", "Nazwa świata"),
            ("Game", "Gra"),
            ("World", "Świat"),
            ("More", "Więcej"),
            ("Game Mode", "Tryb gry"),
            ("Difficulty", "Trudność"),
            ("Allow Commands", "Zezwól na komendy"),
            ("World Type", "Typ świata"),
            ("Customize", "Dostosuj"),
            ("Generate Structures", "Generuj struktury"),
            ("Bonus Chest", "Skrzynia startowa"),
            ("Language", "Język"),
            ("Language...", "Język..."),
            ("Refresh", "Odśwież"),
        ],
        "tr_tr" => &[
            ("Singleplayer", "Tek oyunculu"),
            ("Multiplayer", "Çok oyunculu"),
            ("Options...", "Seçenekler..."),
            ("Quit Game", "Oyundan çık"),
            ("Back", "Geri"),
            ("Done", "Bitti"),
            ("Cancel", "İptal"),
            ("Create New World", "Yeni dünya oluştur"),
            ("World Name", "Dünya adı"),
            ("Game", "Oyun"),
            ("World", "Dünya"),
            ("More", "Daha fazla"),
            ("Game Mode", "Oyun modu"),
            ("Difficulty", "Zorluk"),
            ("Allow Commands", "Komutlara izin ver"),
            ("World Type", "Dünya türü"),
            ("Customize", "Özelleştir"),
            ("Generate Structures", "Yapılar oluştur"),
            ("Bonus Chest", "Bonus sandığı"),
            ("Language", "Dil"),
            ("Language...", "Dil..."),
            ("Refresh", "Yenile"),
        ],
        "vi_vn" => &[
            ("Singleplayer", "Một người chơi"),
            ("Multiplayer", "Nhiều người chơi"),
            ("Minecraft Realms", "Minecraft Realms"),
            ("Options...", "Tùy chọn..."),
            ("Quit Game", "Thoát trò chơi"),
            ("Play Multiplayer", "Chơi nhiều người"),
            ("Back", "Quay lại"),
            ("Done", "Xong"),
            ("Cancel", "Hủy"),
            ("Create New World", "Tạo thế giới mới"),
            ("World Name", "Tên thế giới"),
            ("Game", "Trò chơi"),
            ("World", "Thế giới"),
            ("More", "Thêm"),
            ("Game Mode", "Chế độ trò chơi"),
            ("Difficulty", "Độ khó"),
            ("Allow Commands", "Cho phép lệnh"),
            ("World Type", "Loại thế giới"),
            ("Customize", "Tùy chỉnh"),
            (
                "Seed for the world generator",
                "Hạt giống cho trình tạo thế giới",
            ),
            (
                "Leave blank for a random seed",
                "Để trống để có hạt giống ngẫu nhiên",
            ),
            ("Generate Structures", "Tạo cấu trúc"),
            ("Bonus Chest", "Rương thưởng"),
            ("Game Rules", "Quy tắc trò chơi"),
            ("Experiments", "Thí nghiệm"),
            ("Data Packs", "Gói dữ liệu"),
            (
                "Scanning for games on your local network",
                "Đang tìm trò chơi trên mạng cục bộ",
            ),
            ("Join Server", "Tham gia máy chủ"),
            ("Direct Connection", "Kết nối trực tiếp"),
            ("Add Server", "Thêm máy chủ"),
            ("Edit", "Sửa"),
            ("Delete", "Xóa"),
            ("Refresh", "Làm mới"),
            ("Language", "Ngôn ngữ"),
            ("Language...", "Ngôn ngữ..."),
            ("Video Settings...", "Cài đặt video..."),
            ("Controls...", "Điều khiển..."),
            ("Accessibility Settings...", "Cài đặt trợ năng..."),
        ],
        "zh_cn" => &[
            ("Singleplayer", "单人游戏"),
            ("Multiplayer", "多人游戏"),
            ("Minecraft Realms", "Minecraft Realms"),
            ("Options...", "选项..."),
            ("Quit Game", "退出游戏"),
            ("Play Multiplayer", "进行多人游戏"),
            ("Back", "返回"),
            ("Done", "完成"),
            ("Cancel", "取消"),
            ("Create New World", "创建新世界"),
            ("World Name", "世界名称"),
            ("Game", "游戏"),
            ("World", "世界"),
            ("More", "更多"),
            ("Game Mode", "游戏模式"),
            ("Difficulty", "难度"),
            ("Allow Commands", "允许命令"),
            ("World Type", "世界类型"),
            ("Customize", "自定义"),
            ("Seed for the world generator", "世界生成器的种子"),
            ("Leave blank for a random seed", "留空可获得随机种子"),
            ("Generate Structures", "生成结构"),
            ("Bonus Chest", "奖励箱"),
            ("Game Rules", "游戏规则"),
            ("Experiments", "实验性内容"),
            ("Data Packs", "数据包"),
            (
                "Scanning for games on your local network",
                "正在扫描局域网上的游戏",
            ),
            ("Join Server", "加入服务器"),
            ("Direct Connection", "直接连接"),
            ("Add Server", "添加服务器"),
            ("Edit", "编辑"),
            ("Delete", "删除"),
            ("Refresh", "刷新"),
            ("Language", "语言"),
            ("Language...", "语言..."),
            ("Video Settings...", "视频设置..."),
            ("Controls...", "控制..."),
            ("Accessibility Settings...", "辅助功能设置..."),
        ],
        "zh_tw" => &[
            ("Singleplayer", "單人遊戲"),
            ("Multiplayer", "多人遊戲"),
            ("Options...", "選項..."),
            ("Quit Game", "結束遊戲"),
            ("Back", "返回"),
            ("Done", "完成"),
            ("Cancel", "取消"),
            ("Create New World", "建立新世界"),
            ("World Name", "世界名稱"),
            ("Game", "遊戲"),
            ("World", "世界"),
            ("More", "更多"),
            ("Game Mode", "遊戲模式"),
            ("Difficulty", "難度"),
            ("Allow Commands", "允許指令"),
            ("World Type", "世界類型"),
            ("Generate Structures", "生成結構"),
            ("Bonus Chest", "獎勵箱"),
            ("Language", "語言"),
            ("Language...", "語言..."),
            ("Refresh", "重新整理"),
        ],
        _ => &[],
    };
    entries
        .iter()
        .find(|(candidate, _)| *candidate == key)
        .map(|(_, value)| *value)
        .unwrap_or(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_list_is_unique_and_non_empty() {
        assert!(LANGUAGES.len() >= 90);
        let mut codes = std::collections::HashSet::new();
        for entry in LANGUAGES {
            assert!(codes.insert(entry.code));
            assert!(!entry.name.is_empty());
            assert!(!entry.native.is_empty());
        }
    }

    #[test]
    fn required_languages_are_present() {
        for code in ["en_us", "en_gb", "vi_vn", "zh_cn", "zh_tw"] {
            assert!(
                LANGUAGES.iter().any(|entry| entry.code == code),
                "missing language: {code}"
            );
        }
    }

    #[test]
    fn translations_fall_back_to_english() {
        let english = LANGUAGES.iter().position(|l| l.code == "en_us").unwrap();
        assert_eq!(translate(english, "Singleplayer"), "Singleplayer");
        let german = LANGUAGES.iter().position(|l| l.code == "de_de").unwrap();
        assert_eq!(translate(german, "Singleplayer"), "Einzelspieler");
    }
}
