"""Find the translatable pieces of a page: their exact position in the HTML, so a translation can be
dropped in without touching the markup around it."""
import re
from html.parser import HTMLParser

INLINE = {"a", "strong", "b", "em", "i", "br", "span", "code", "small", "sup", "sub", "u", "abbr"}
CONTAINERS = {"p", "li", "h1", "h2", "h3", "h4", "h5", "h6", "td", "th", "a", "button", "span", "div",
              "label", "option", "figcaption", "dt", "dd", "summary", "strong", "b", "em", "small",
              "blockquote", "caption", "title", "code"}
VOID = {"br", "img", "source", "meta", "link", "input", "hr", "wbr", "area", "base", "col", "embed", "param", "track"}
ATTRS = {"alt", "placeholder", "title", "aria-label", "data-tooltip"}
META = {"description", "og:title", "og:description", "twitter:title", "twitter:description"}
LETTER = re.compile(r"[^\W\d_]", re.UNICODE)


def norm(s):
    return re.sub(r"\s+", " ", s).strip()


def has_words(s):
    text = re.sub(r"<[^>]*>", "", s)
    return bool(LETTER.search(text))


class Node:
    def __init__(self, tag, attrs, start, inner_start, parent):
        self.tag, self.attrs, self.start, self.inner_start, self.parent = tag, attrs, start, inner_start, parent
        self.children, self.texts, self.inner_end = [], [], None


class Scanner(HTMLParser):
    def __init__(self, html):
        super().__init__(convert_charrefs=False)
        self.html = html
        self.line_offsets = [0]
        for line in html.splitlines(keepends=True):
            self.line_offsets.append(self.line_offsets[-1] + len(line))
        self.root = Node("#root", [], 0, 0, None)
        self.cur = self.root
        self.raw = 0  # inside <script>/<style>
        self.attr_spans = []  # (node, attr, start, end)

    def pos(self):
        line, col = self.getpos()
        return self.line_offsets[line - 1] + col

    def handle_starttag(self, tag, attrs):
        start = self.pos()
        text = self.get_starttag_text()
        node = Node(tag, attrs, start, start + len(text), self.cur)
        self.cur.children.append(node)
        # attribute value spans inside the raw start tag
        for name, value in attrs:
            if not value:
                continue
            wanted = name in ATTRS or (tag == "meta" and name == "content" and
                                       (dict(attrs).get("name") in META or dict(attrs).get("property") in META))
            if wanted and has_words(value):
                m = re.search(r'\s%s\s*=\s*(["\'])(.*?)\1' % re.escape(name), text, re.S)
                if m:
                    self.attr_spans.append((node, name, start + m.start(2), start + m.end(2)))
        if tag in VOID or text.endswith("/>"):
            node.inner_end = node.inner_start
            return
        if tag in ("script", "style"):
            self.raw += 1
        self.cur = node

    def handle_startendtag(self, tag, attrs):
        self.handle_starttag(tag, attrs)

    def handle_endtag(self, tag):
        if tag in VOID:
            return
        start = self.pos()
        n = self.cur
        while n is not self.root and n.tag != tag:
            n.inner_end = start
            n = n.parent
        if n is self.root:
            return
        n.inner_end = start
        if tag in ("script", "style"):
            self.raw -= 1
        self.cur = n.parent

    def handle_data(self, data):
        if self.raw:
            return
        start = self.pos()
        self.cur.texts.append((start, start + len(data)))

    def handle_entityref(self, name):
        self.handle_data("&" + name + ";")

    def handle_charref(self, name):
        self.handle_data("&#" + name + ";")


def inline_only(node):
    """Only phrasing markup inside (links, bold, icons...). A span with a class or id is layout, not
    phrasing, so its parent is split into separate pieces instead of being translated as one."""
    for c in node.children:
        if c.tag not in INLINE or not inline_only(c):
            return False
        if c.tag == "span" and any(k in ("class", "id") for k, _ in c.attrs):
            return False
    return True


def segments(html):
    """List of (start, end, kind) spans to translate, in document order."""
    s = Scanner(html)
    s.feed(html)
    s.close()
    out = []
    taken = []

    def visit(node):
        if node.tag in ("script", "style", "svg"):
            return
        if node.tag in CONTAINERS and node.inner_end is not None and inline_only(node):
            inner = html[node.inner_start:node.inner_end]
            if has_words(inner):
                lead = len(inner) - len(inner.lstrip())
                trail = len(inner) - len(inner.rstrip())
                out.append((node.inner_start + lead, node.inner_end - trail, "html"))
                taken.append((node.inner_start, node.inner_end))
                return
        for a, b in node.texts:
            t = html[a:b]
            if has_words(t):
                lead = len(t) - len(t.lstrip())
                trail = len(t) - len(t.rstrip())
                out.append((a + lead, b - trail, "text"))
        for c in node.children:
            visit(c)

    visit(s.root)
    for node, name, a, b in s.attr_spans:
        if not any(x <= a < y for x, y in taken):
            out.append((a, b, "attr"))
    out.sort()
    return out
