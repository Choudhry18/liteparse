import os, re, sys, collections, html
d = sys.argv[1]
def toks(p):
    t = open(p, encoding='utf-8', errors='replace').read()
    t = re.sub(r'<[^>]+>', ' ', t)
    t = html.unescape(t)
    return collections.Counter(re.findall(r'[A-Za-z0-9]+', t.lower()))
rows = []
for f in sorted(os.listdir(os.path.join(d, 'main'))):
    a = os.path.join(d, 'main', f); b = os.path.join(d, 'br', f)
    if not os.path.exists(b): continue
    if open(a,'rb').read() == open(b,'rb').read(): continue
    ta, tb = toks(a), toks(b)
    lost = ta - tb; gained = tb - ta
    rows.append((sum(lost.values()), sum(gained.values()), f, list(lost.items())[:8], list(gained.items())[:8]))
rows.sort(reverse=True)
for r in rows[:40]:
    print(r[0], r[1], r[2], 'LOST', r[3], 'GAIN', r[4])
print('pages with loss>0:', sum(1 for r in rows if r[0] > 0), 'gain>0:', sum(1 for r in rows if r[1] > 0), 'of', len(rows))
