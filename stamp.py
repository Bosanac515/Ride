#!/usr/bin/env python3
"""Run before every push. Puts one version number on every file the page asks for, so a browser that kept
yesterday's files never mixes them with today's."""
import glob, hashlib, re
files = sorted(f for e in ('js', 'css', 'mesh', 'webp', 'wasm', 'mp3') for f in glob.glob('*.' + e))
texts = [f for f in files if f.endswith(('.js', '.css'))] + ['index.html']
names = '|'.join(re.escape(f) for f in files)
bare = lambda s: re.sub(rf'({names})\?v=\w+', r'\1', s)
page = {f: bare(open(f, encoding='utf8').read()) for f in texts}
h = hashlib.sha256()
for f in sorted(set(files) | set(texts)): h.update(page[f].encode() if f in page else open(f, 'rb').read())
v = h.hexdigest()[:8]
for f, s in page.items(): open(f, 'w', encoding='utf8').write(re.sub(rf'''(["'(`](?:\./)?)({names})(["')`])''', rf'\1\2?v={v}\3', s))
print('version', v)
