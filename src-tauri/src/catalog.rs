// Language catalog. The user only ever sees languages; packs are an
// internal detail managed in the background.

pub struct Pack {
    pub id: &'static str,
    pub size: u64,
    pub blob_sha1: &'static str,
}

pub struct Language {
    pub code: &'static str,
    pub name: &'static str,
    pub pack: &'static str,
}

pub const VAD_SIZE: u64 = 1936861;
pub const VAD_BLOB_SHA1: &str = "a7c248644718ed29544de783889463a292995045";

pub const PACKS: &[Pack] = &[
    Pack {
        id: "am",
        size: 36730123,
        blob_sha1: "16a7dd25be899759c681947841406842d7687f32",
    },
    Pack {
        id: "ar",
        size: 31288207,
        blob_sha1: "e5b5af55e1ffcb6a8810ac80c3f84070c519e02d",
    },
    Pack {
        id: "be",
        size: 36771925,
        blob_sha1: "4511fad2161cfce94c09f848f9a7ce9930f0c2af",
    },
    Pack {
        id: "bg-sr-hr-bs-sl-mk",
        size: 36792926,
        blob_sha1: "b9ac452fb4267758da0232cb4420d6fa2fa7e804",
    },
    Pack {
        id: "bn",
        size: 35834382,
        blob_sha1: "ee34ebaeaf5d2688142e9a1fb9daab21744f19a0",
    },
    Pack {
        id: "el",
        size: 35845004,
        blob_sha1: "5818dac493899ecc51719473660717419e3ff072",
    },
    Pack {
        id: "en-es-it-pt",
        size: 32201841,
        blob_sha1: "fa7fd4dd5521159511303a93b307cef17dfbd7b7",
    },
    Pack {
        id: "en-fa",
        size: 30111631,
        blob_sha1: "7e05ada18689b74815f301c02157c898bbd855a5",
    },
    Pack {
        id: "en-km",
        size: 30127841,
        blob_sha1: "d27d2c9df9ecf6fdb60a7a4f5a08e22a402c2264",
    },
    Pack {
        id: "en-ru-uk",
        size: 33400935,
        blob_sha1: "b3c9fc7d8f0270eaeae847dfb85d43e81450308f",
    },
    Pack {
        id: "fa",
        size: 35815700,
        blob_sha1: "548616f1c77cf1bc24e23b851b1d4f83310f2871",
    },
    Pack {
        id: "fr-de",
        size: 32274593,
        blob_sha1: "12ade73014b8d33d2b7b12fa23b8e8fd5e9180e0",
    },
    Pack {
        id: "gu-bn-pa-si-or-as",
        size: 38290793,
        blob_sha1: "55dd275c1bdfaf5ed1d01f5681bac8d145a0c1f2",
    },
    Pack {
        id: "he",
        size: 37799563,
        blob_sha1: "31950e1a4d12af7f8964f91aefaf7d0b8449eb45",
    },
    Pack {
        id: "hi-mr-ur",
        size: 31845599,
        blob_sha1: "27176a4e7ca0cb5f1b4fe709a5c60c257c372aeb",
    },
    Pack {
        id: "hu-fi-et",
        size: 37774766,
        blob_sha1: "06470ed242f8447ce4fbd9ff5474ab6a1bc18161",
    },
    Pack {
        id: "id-ms",
        size: 31307751,
        blob_sha1: "e62b09365ba24bfeb475a8704dd6c37104669bf6",
    },
    Pack {
        id: "ja",
        size: 38764152,
        blob_sha1: "72c82e4d2acc91d8a00adabec8f50d2e7c1266e4",
    },
    Pack {
        id: "ka-hy",
        size: 36813389,
        blob_sha1: "912d07579523bce90740b97f6c34507873ecd3dd",
    },
    Pack {
        id: "kk-ky",
        size: 37766871,
        blob_sha1: "2c7ee4f5d434a94861f4b47bc2fa406a59605ee1",
    },
    Pack {
        id: "ko",
        size: 37771646,
        blob_sha1: "f9bdfb76ffc02fc10a2ae16b1b759f62f5679b08",
    },
    Pack {
        id: "ku",
        size: 36787172,
        blob_sha1: "de6b8d4792a4e1aaaba0ccf8cc228ff0fa72f65a",
    },
    Pack {
        id: "lt-lv",
        size: 36807639,
        blob_sha1: "86b59bf69fd4cba0d93dbf651f8c6f20320f57d8",
    },
    Pack {
        id: "mn",
        size: 36715471,
        blob_sha1: "a41a44c3da359041fa0ba9e0a9220cd4bd11a799",
    },
    Pack {
        id: "my",
        size: 35838550,
        blob_sha1: "43675ed1906ef782fd3e6638925d9512b7a50d9a",
    },
    Pack {
        id: "nl-sv-no-da-is-af",
        size: 38278216,
        blob_sha1: "3899856af968762647f00c6d296a93497e87b93b",
    },
    Pack {
        id: "pl-cs-sk",
        size: 31813790,
        blob_sha1: "793fdfaa21522e330f0e2d62b8bd8154be4d40df",
    },
    Pack {
        id: "ro-sq",
        size: 36809390,
        blob_sha1: "46092b338d97dc2892daa5025f33ea5ce5cccf6c",
    },
    Pack {
        id: "ta-te-kn-ml",
        size: 38749394,
        blob_sha1: "023013fca051f4992c716fc187a42eb3ffd15deb",
    },
    Pack {
        id: "tg",
        size: 36742404,
        blob_sha1: "4890e8659d226ac50c34392eb592f522c1387aa7",
    },
    Pack {
        id: "th-lo",
        size: 36804890,
        blob_sha1: "63c26a1290c918b402e7cb198f3a9e934bc73ff5",
    },
    Pack {
        id: "tk",
        size: 36778359,
        blob_sha1: "4747052681da3087fc354083ac8924fad98e2e24",
    },
    Pack {
        id: "tr-az",
        size: 31313514,
        blob_sha1: "1aaa2c366bd33dc6d269f126d5704a2b4aecc2c7",
    },
    Pack {
        id: "tt-ba",
        size: 37754690,
        blob_sha1: "a1416247f9cfb009222f5ae4fe6ee2463b132fdb",
    },
    Pack {
        id: "uz",
        size: 34192850,
        blob_sha1: "c401f86636f691edb358866ac1deafed68cc812f",
    },
    Pack {
        id: "vi",
        size: 36794081,
        blob_sha1: "eeb9ddeb0ea627bf6e808eb1381d3c5a2d6fd790",
    },
    Pack {
        id: "yue",
        size: 39728127,
        blob_sha1: "072482a3ba57013df0d1028769ff7af8dfa1e42d",
    },
    Pack {
        id: "zh",
        size: 37248441,
        blob_sha1: "ba43ae0609a817720c61a403bf7f7dd3039740b4",
    },
];

pub const LANGUAGES: &[Language] = &[
    Language {
        code: "af",
        name: "Afrikaans",
        pack: "nl-sv-no-da-is-af",
    },
    Language {
        code: "sq",
        name: "Albanian",
        pack: "ro-sq",
    },
    Language {
        code: "am",
        name: "Amharic",
        pack: "am",
    },
    Language {
        code: "ar",
        name: "Arabic",
        pack: "ar",
    },
    Language {
        code: "hy",
        name: "Armenian",
        pack: "ka-hy",
    },
    Language {
        code: "as",
        name: "Assamese",
        pack: "gu-bn-pa-si-or-as",
    },
    Language {
        code: "az",
        name: "Azerbaijani",
        pack: "tr-az",
    },
    Language {
        code: "ba",
        name: "Bashkir",
        pack: "tt-ba",
    },
    Language {
        code: "be",
        name: "Belarusian",
        pack: "be",
    },
    Language {
        code: "bn",
        name: "Bengali",
        pack: "gu-bn-pa-si-or-as",
    },
    Language {
        code: "bs",
        name: "Bosnian",
        pack: "bg-sr-hr-bs-sl-mk",
    },
    Language {
        code: "bg",
        name: "Bulgarian",
        pack: "bg-sr-hr-bs-sl-mk",
    },
    Language {
        code: "my",
        name: "Burmese",
        pack: "my",
    },
    Language {
        code: "yue",
        name: "Cantonese",
        pack: "yue",
    },
    Language {
        code: "zh-Hans",
        name: "Chinese (Simplified)",
        pack: "zh",
    },
    Language {
        code: "zh-Hant",
        name: "Chinese (Traditional)",
        pack: "zh",
    },
    Language {
        code: "hr",
        name: "Croatian",
        pack: "bg-sr-hr-bs-sl-mk",
    },
    Language {
        code: "cs",
        name: "Czech",
        pack: "pl-cs-sk",
    },
    Language {
        code: "da",
        name: "Danish",
        pack: "nl-sv-no-da-is-af",
    },
    Language {
        code: "nl",
        name: "Dutch",
        pack: "nl-sv-no-da-is-af",
    },
    Language {
        code: "en",
        name: "English",
        pack: "en-fa",
    },
    Language {
        code: "et",
        name: "Estonian",
        pack: "hu-fi-et",
    },
    Language {
        code: "fi",
        name: "Finnish",
        pack: "hu-fi-et",
    },
    Language {
        code: "fr",
        name: "French",
        pack: "fr-de",
    },
    Language {
        code: "ka",
        name: "Georgian",
        pack: "ka-hy",
    },
    Language {
        code: "de",
        name: "German",
        pack: "fr-de",
    },
    Language {
        code: "el",
        name: "Greek",
        pack: "el",
    },
    Language {
        code: "gu",
        name: "Gujarati",
        pack: "gu-bn-pa-si-or-as",
    },
    Language {
        code: "he",
        name: "Hebrew",
        pack: "he",
    },
    Language {
        code: "hi",
        name: "Hindi",
        pack: "hi-mr-ur",
    },
    Language {
        code: "hu",
        name: "Hungarian",
        pack: "hu-fi-et",
    },
    Language {
        code: "is",
        name: "Icelandic",
        pack: "nl-sv-no-da-is-af",
    },
    Language {
        code: "id",
        name: "Indonesian",
        pack: "id-ms",
    },
    Language {
        code: "it",
        name: "Italian",
        pack: "en-es-it-pt",
    },
    Language {
        code: "ja",
        name: "Japanese",
        pack: "ja",
    },
    Language {
        code: "kn",
        name: "Kannada",
        pack: "ta-te-kn-ml",
    },
    Language {
        code: "kk",
        name: "Kazakh",
        pack: "kk-ky",
    },
    Language {
        code: "km",
        name: "Khmer",
        pack: "en-km",
    },
    Language {
        code: "ko",
        name: "Korean",
        pack: "ko",
    },
    Language {
        code: "ku-Kurmanji",
        name: "Kurdish (Kurmanji)",
        pack: "ku",
    },
    Language {
        code: "ku-Sorani",
        name: "Kurdish (Sorani)",
        pack: "ku",
    },
    Language {
        code: "ky",
        name: "Kyrgyz",
        pack: "kk-ky",
    },
    Language {
        code: "lo",
        name: "Lao",
        pack: "th-lo",
    },
    Language {
        code: "lv",
        name: "Latvian",
        pack: "lt-lv",
    },
    Language {
        code: "lt",
        name: "Lithuanian",
        pack: "lt-lv",
    },
    Language {
        code: "mk",
        name: "Macedonian",
        pack: "bg-sr-hr-bs-sl-mk",
    },
    Language {
        code: "ms",
        name: "Malay",
        pack: "id-ms",
    },
    Language {
        code: "ml",
        name: "Malayalam",
        pack: "ta-te-kn-ml",
    },
    Language {
        code: "mr",
        name: "Marathi",
        pack: "hi-mr-ur",
    },
    Language {
        code: "mn",
        name: "Mongolian",
        pack: "mn",
    },
    Language {
        code: "no-Bokmål",
        name: "Norwegian (Bokmål)",
        pack: "nl-sv-no-da-is-af",
    },
    Language {
        code: "no-Nynorsk",
        name: "Norwegian (Nynorsk)",
        pack: "nl-sv-no-da-is-af",
    },
    Language {
        code: "or",
        name: "Odia",
        pack: "gu-bn-pa-si-or-as",
    },
    Language {
        code: "fa",
        name: "Persian",
        pack: "en-fa",
    },
    Language {
        code: "pl",
        name: "Polish",
        pack: "pl-cs-sk",
    },
    Language {
        code: "pt",
        name: "Portuguese",
        pack: "en-es-it-pt",
    },
    Language {
        code: "pa",
        name: "Punjabi",
        pack: "gu-bn-pa-si-or-as",
    },
    Language {
        code: "ro",
        name: "Romanian",
        pack: "ro-sq",
    },
    Language {
        code: "ru",
        name: "Russian",
        pack: "en-ru-uk",
    },
    Language {
        code: "sr",
        name: "Serbian (Cyrillic)",
        pack: "bg-sr-hr-bs-sl-mk",
    },
    Language {
        code: "sr_latn",
        name: "Serbian (Latin)",
        pack: "bg-sr-hr-bs-sl-mk",
    },
    Language {
        code: "si",
        name: "Sinhala",
        pack: "gu-bn-pa-si-or-as",
    },
    Language {
        code: "sk",
        name: "Slovak",
        pack: "pl-cs-sk",
    },
    Language {
        code: "sl",
        name: "Slovenian",
        pack: "bg-sr-hr-bs-sl-mk",
    },
    Language {
        code: "es",
        name: "Spanish",
        pack: "en-es-it-pt",
    },
    Language {
        code: "sv",
        name: "Swedish",
        pack: "nl-sv-no-da-is-af",
    },
    Language {
        code: "tg",
        name: "Tajik",
        pack: "tg",
    },
    Language {
        code: "ta",
        name: "Tamil",
        pack: "ta-te-kn-ml",
    },
    Language {
        code: "tt",
        name: "Tatar",
        pack: "tt-ba",
    },
    Language {
        code: "te",
        name: "Telugu",
        pack: "ta-te-kn-ml",
    },
    Language {
        code: "th",
        name: "Thai",
        pack: "th-lo",
    },
    Language {
        code: "tr",
        name: "Turkish",
        pack: "tr-az",
    },
    Language {
        code: "tk",
        name: "Turkmen",
        pack: "tk",
    },
    Language {
        code: "uk",
        name: "Ukrainian",
        pack: "en-ru-uk",
    },
    Language {
        code: "ur",
        name: "Urdu",
        pack: "hi-mr-ur",
    },
    Language {
        code: "uz-Cyrl",
        name: "Uzbek (Cyrillic)",
        pack: "uz",
    },
    Language {
        code: "uz-Latn",
        name: "Uzbek (Latin)",
        pack: "uz",
    },
    Language {
        code: "vi",
        name: "Vietnamese",
        pack: "vi",
    },
];

pub fn pack(id: &str) -> Option<&'static Pack> {
    PACKS.iter().find(|p| p.id == id)
}

pub fn language(code: &str) -> Option<&'static Language> {
    LANGUAGES.iter().find(|l| l.code == code)
}
