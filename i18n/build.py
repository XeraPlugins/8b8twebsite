#!/usr/bin/env python3
"""Build every language version of the translated pages from the English pages.

    python3 i18n/build.py            # rebuild all languages
    python3 i18n/build.py --catalogue  # rewrite i18n/en.tsv, the list of English text to translate
    python3 i18n/build.py --check     # report missing or broken translations, build nothing

The English pages are the only source of layout. Each language folder (/es/, /ja/, ...) is generated
from them by swapping the text for the translation in i18n/<language>.tsv ("id<TAB>text" per line,
ids from i18n/en.tsv). Anything not translated stays English, so a page always builds.
"""
import hashlib, html as htmllib, json, os, re, sys
sys.path.insert(0, os.path.dirname(__file__))
from segments import segments, norm

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
I18N = os.path.join(ROOT, "i18n")
PAGES = ["index", "about", "commands", "vote", "terms", "privacy", "stats", "lce"]
LEGAL = {"terms": r'(<p class="legal-updated">.*?</p>\n)', "privacy": r'(<p class="pp-meta">.*?</p>\n)'}
SITE = "https://8b8t.com"
# folder: (html lang, JS/date locale, og:locale, direction)
LANGS = {
    "ar": ("ar", "ar", "ar_AR", "rtl"), "bn": ("bn", "bn-BD", "bn_BD", "ltr"), "cs": ("cs", "cs-CZ", "cs_CZ", "ltr"),
    "de": ("de", "de-DE", "de_DE", "ltr"), "es": ("es", "es-ES", "es_ES", "ltr"), "fa": ("fa", "fa-IR", "fa_IR", "rtl"),
    "fil": ("fil", "fil-PH", "tl_PH", "ltr"), "fr": ("fr", "fr-FR", "fr_FR", "ltr"), "he": ("he", "he-IL", "he_IL", "rtl"),
    "hi": ("hi", "hi-IN", "hi_IN", "ltr"), "id": ("id", "id-ID", "id_ID", "ltr"), "it": ("it", "it-IT", "it_IT", "ltr"),
    "ja": ("ja", "ja-JP", "ja_JP", "ltr"), "ko": ("ko", "ko-KR", "ko_KR", "ltr"), "ms": ("ms", "ms-MY", "ms_MY", "ltr"),
    "nl": ("nl", "nl-NL", "nl_NL", "ltr"), "pl": ("pl", "pl-PL", "pl_PL", "ltr"), "pt": ("pt", "pt-BR", "pt_BR", "ltr"),
    "ru": ("ru", "ru-RU", "ru_RU", "ltr"), "th": ("th", "th-TH", "th_TH", "ltr"), "tr": ("tr", "tr-TR", "tr_TR", "ltr"),
    "uk": ("uk", "uk-UA", "uk_UA", "ltr"), "ur": ("ur", "ur-PK", "ur_PK", "rtl"), "vi": ("vi", "vi-VN", "vi_VN", "ltr"),
    "zh": ("zh-CN", "zh-CN", "zh_CN", "ltr"), "zh-tw": ("zh-TW", "zh-TW", "zh_TW", "ltr"),
    "bg": ("bg", "bg-BG", "bg_BG", "ltr"), "hu": ("hu", "hu-HU", "hu_HU", "ltr"),
    "lt": ("lt", "lt-LT", "lt_LT", "ltr"), "ro": ("ro", "ro-RO", "ro_RO", "ltr"),
}
TRANSLATABLE_ATTRS = re.compile(r'\s(?:alt|title|aria-label|data-tooltip|placeholder)="[^"]*"')


# Names, commands, numbers and addresses that read the same in every language.
KEEP_ENGLISH = {"456K", "2× Intel Xeon Gold 6140", "256GB DDR4", "MinecraftServers.org", "Minecraft.menu",
                "Minecraft-Servers.gg", "Minecraft Server List", "NameMC", "Legacy Console Edition", "Legacy", "Legacy Console",
                "K/D"}
KEEP_PATTERN = re.compile(r'^(/[a-z ]+|[\w.-]+\.(org|com|gg|me|menu)|<a href="mailto:[^"]+">[^<]+</a>)$')


def key_id(text):
    return hashlib.sha1(text.encode("utf-8")).hexdigest()[:8]


def split_core(raw):
    """Icons and empty spans at either end stay as they are; only the text between is translated."""
    prefix = ""
    while True:
        m = re.match(r"\s*<(\w+)\b[^>]*>\s*</\1>\s*", raw[len(prefix):])
        if not m:
            break
        prefix += m.group(0)
    suffix = ""
    while True:
        m = re.search(r"\s*<(\w+)\b[^>]*>\s*</\1>\s*$", raw[len(prefix):len(raw) - len(suffix)])
        if not m or m.start() == 0:
            break
        suffix = m.group(0) + suffix
    return prefix, raw[len(prefix):len(raw) - len(suffix)], suffix


def page_html(page):
    with open(os.path.join(ROOT, page + ".html"), encoding="utf-8") as f:
        return f.read()


def ui_strings():
    with open(os.path.join(I18N, "ui.txt"), encoding="utf-8") as f:
        return [line.rstrip("\n") for line in f if line.strip() and not line.startswith("#")]


def catalogue():
    """Ordered {id: English} for all pages and the interface strings."""
    out = {}
    for page in PAGES:
        html = page_html(page)
        for a, b, kind in segments(html):
            core = norm(split_core(html[a:b])[1])
            if core in KEEP_ENGLISH or KEEP_PATTERN.match(core):
                continue
            if core and re.search(r"[^\W\d_]", re.sub(r"<[^>]*>", "", core)):
                out.setdefault(key_id(core), core)
    for s in ui_strings():
        out.setdefault(key_id(s), s)
    return out


def load_tsv(lang):
    path = os.path.join(I18N, lang + ".tsv")
    result = {}
    if not os.path.exists(path):
        return result
    with open(path, encoding="utf-8") as f:
        for n, line in enumerate(f, 1):
            line = line.rstrip("\n")
            if not line or line.startswith("#"):
                continue
            if "\t" not in line:
                raise SystemExit(f"{lang}.tsv line {n}: missing tab")
            k, v = line.split("\t", 1)
            result[k.strip()] = v.strip()
    return result


def tags(s):
    return sorted(TRANSLATABLE_ATTRS.sub("", t) for t in re.findall(r"<[^>]+>", s))


def check(lang, cat, tr, quiet=False):
    problems = []
    for k, v in tr.items():
        if k not in cat:
            problems.append(f"unknown id {k}")
        elif tags(cat[k]) != tags(v):
            problems.append(f"{k}: markup differs from English: {cat[k][:60]!r}")
    missing = [k for k in cat if k not in tr]
    if not quiet:
        print(f"{lang}: {len(tr)} translated, {len(missing)} left in English, {len(problems)} problems")
    for p in problems:
        print("   ", p)
    return problems, missing


def localise_paths(html, page, lang):
    meta = LANGS[lang]
    html = html.replace('<html lang="en">', f'<html lang="{meta[0]}" dir="{meta[3]}">', 1)
    html = re.sub(r'''(href=|src=|srcset=|url\()(["']?)assets/''', r"\1\2../assets/", html)
    html = html.replace(f'{SITE}/{page}.html', f'{SITE}/{lang}/{page}.html')
    html = html.replace('content="en_US"', f'content="{meta[2]}"')

    def fix(m):  # relative links to pages that only exist in English point back up a folder
        name = m.group(2)
        return m.group(0) if name in PAGES else f"{m.group(1)}../{name}.html"
    return re.sub(r'(href=")(?!\.\./|https?:|/|#|mailto:)([a-z0-9-]+)\.html', fix, html)


def alternates(page):
    links = [f'    <link rel="alternate" hreflang="x-default" href="{SITE}/{page}.html">',
             f'    <link rel="alternate" hreflang="en" href="{SITE}/{page}.html">']
    links += [f'    <link rel="alternate" hreflang="{LANGS[l][0]}" href="{SITE}/{l}/{page}.html">' for l in sorted(LANGS)]
    return "    <!-- i18n:alternates (generated by i18n/build.py) -->\n" + "\n".join(links) + "\n    <!-- /i18n:alternates -->\n"


def with_alternates(html, page):
    html = re.sub(r"    <!-- i18n:alternates.*?<!-- /i18n:alternates -->\n", "", html, flags=re.S)
    return html.replace("</head>", alternates(page) + "</head>", 1)


def build_page(page, lang, cat, tr):
    html = page_html(page)
    for a, b, kind in reversed(segments(html)):
        prefix, core, suffix = split_core(html[a:b])
        text = tr.get(key_id(norm(core)))
        if text is None:
            continue
        if kind == "attr":
            text = text.replace('"', "&quot;")
        html = html[:a] + prefix + text + suffix + html[b:]
    html = localise_paths(html, page, lang)
    if page in LEGAL:
        note_en = [s for s in ui_strings() if "__EN__" in s][0]
        note = tr.get(key_id(note_en), note_en).replace("__EN__", f"../{page}.html")
        cls = "legal-binding" if page == "terms" else "pp-binding legal-binding"
        html = re.sub(LEGAL[page], lambda m: m.group(1) + f'                <p class="{cls}">{note}</p>\n', html, count=1)
    strings = {s: tr[key_id(s)] for s in ui_strings() if key_id(s) in tr}
    data = json.dumps({"lang": lang, "locale": LANGS[lang][1], "strings": strings}, ensure_ascii=False).replace("</", "<\\/")
    html = html.replace('<script src="../assets/components.js', f"<script>window.I18N = {data};</script>\n" + '<script src="../assets/components.js', 1)
    return with_alternates(html, page)


def main():
    cat = catalogue()
    if "--catalogue" in sys.argv:
        with open(os.path.join(I18N, "en.tsv"), "w", encoding="utf-8") as f:
            f.write("# English text to translate: id<TAB>text. Copy a line to i18n/<language>.tsv and translate the text.\n")
            f.write("# Keep every <tag> exactly as it is (links, bold, icons); only the words change.\n")
            for k, v in cat.items():
                f.write(f"{k}\t{v}\n")
        print(f"i18n/en.tsv: {len(cat)} strings")
        return
    langs = [a for a in sys.argv[1:] if not a.startswith("--")] or sorted(LANGS)
    bad = False
    for lang in langs:
        tr = load_tsv(lang)
        problems, _ = check(lang, cat, tr)
        bad |= bool(problems)
        if "--check" in sys.argv or problems:
            continue
        os.makedirs(os.path.join(ROOT, lang), exist_ok=True)
        for page in PAGES:
            with open(os.path.join(ROOT, lang, page + ".html"), "w", encoding="utf-8") as f:
                f.write(build_page(page, lang, cat, tr))
    if "--check" not in sys.argv:
        for page in PAGES:  # English pages list their translations too
            html = with_alternates(page_html(page), page)
            with open(os.path.join(ROOT, page + ".html"), "w", encoding="utf-8") as f:
                f.write(html)
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
