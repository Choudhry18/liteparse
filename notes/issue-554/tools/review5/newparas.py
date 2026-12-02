import os, sys, re
d = sys.argv[1]
# paragraphs (non-table lines) present in br but not in main, whose text also appears inside a table cell in br
for f in sorted(os.listdir(os.path.join(d,'main'))):
    a=open(os.path.join(d,'main',f),encoding='utf-8',errors='replace').read()
    b=open(os.path.join(d,'br',f),encoding='utf-8',errors='replace').read()
    if a==b: continue
    al=set(l.strip() for l in a.split('\n'))
    def is_tab(l): return l.startswith('|') or l.startswith('<')
    newp=[l.strip() for l in b.split('\n') if l.strip() and not is_tab(l.strip()) and l.strip() not in al]
    for p in newp:
        core=re.sub(r'[*_\\]','',p)
        if len(core)<6: continue
        # appears in a table cell too?
        inb = b.count(core)
        print(f, '|', inb, '|', p[:150])
