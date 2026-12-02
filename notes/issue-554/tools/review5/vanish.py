import os, re, sys, collections, html
d = sys.argv[1]
def toks(p):
    t = open(p, encoding='utf-8', errors='replace').read()
    t = re.sub(r'<[^>]+>', ' ', t); t = html.unescape(t)
    return collections.Counter(re.findall(r'[A-Za-z0-9]+', t.lower()))
for f in sorted(os.listdir(os.path.join(d, 'main'))):
    a = os.path.join(d, 'main', f); b = os.path.join(d, 'br', f)
    if not os.path.exists(b) or open(a,'rb').read() == open(b,'rb').read(): continue
    ta, tb = toks(a), toks(b)
    v = [w for w in ta if tb[w] == 0]
    v2 = [w for w in tb if ta[w] == 0]
    if v or v2: print(f, 'VANISHED', v[:12], 'NEW', v2[:12])
