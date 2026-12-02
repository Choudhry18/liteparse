import json,sys
d=json.load(sys.stdin)
for p in d['pages']:
  for b in p.get('blocks') or []:
    if 'table' in b['kind']:
      print(b['kind'], 'header_rows=', b.get('header_rows'))
      for r in (b.get('rows') or [])[:int(sys.argv[1]) if len(sys.argv)>1 else 8]: print([ (c['text'], c.get('colspan')) if c.get('colspan') else c['text'] for c in r])
