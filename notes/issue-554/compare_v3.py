"""Compare two full ParseBench-2 runs, and label each page that scores lower with its checked verdict.

Usage: compare_v3.py <main run dir> <branch run dir>

Each run dir is the --output_dir of one `parse-bench run --dataset parsebench-2`. The
verdicts come from `verdicts.tsv` next to this script: pages that a check against the page
image found are a scorer problem, a `main` bug, neutral, or a real regression. A page without
a verdict prints as "NOT CHECKED".
"""
import json
import random
import sys
from pathlib import Path

HERE = Path(__file__).parent
A, B = Path(sys.argv[1]), Path(sys.argv[2])
overlap = {f"{r[0]}/{r[1]}": r[2] for r in json.load(open(HERE / "results/overlap.json"))}
verdicts = {}
for line in open(HERE / "verdicts.tsv"):
    if line.strip() and not line.startswith("#"):
        page, verdict = line.rstrip("\n").split("\t")[:2]
        verdicts[page] = verdict
PRIMARY = {"forms": "forms_v2", "fillable_forms": "forms_v2", "text": "text_next", "layout": "layout_grounding_pass_rate",
           "charts": "chart_next", "headings": "formatting_v2", "strikeout": "formatting_v2", "underline": "formatting_v2"}
TABLES = ["tables", "complex_table_headers", "financial_tables", "insurance_filing_tables", "dense_tables"]


def scores(run):
    res = {}
    for rep in run.glob("parsebench-2/*/liteparse_markdown/_evaluation_report.json"):
        sub = rep.parent.parent.name
        name = "table_next" if sub in TABLES else PRIMARY[sub]
        for r in json.loads(rep.read_text())["per_example_results"]:
            m = {x["metric_name"]: x["value"] for x in (r.get("metrics") or [])}
            v = m.get(name)
            if isinstance(v, (int, float)):
                res[r["example_id"]] = v
    return res


def official(run):
    d = json.load(open(run / "parsebench-2/_score/liteparse_markdown/_next_score.json"))
    return d["next_score"], {k: v["score"] for k, v in d["dimensions"].items()}


def mean(xs):
    return sum(xs) / len(xs) if xs else float("nan")


oa, da = official(A)
ob, db = official(B)
print(f"{'dimension':12} {'main':>8} {'branch':>8} {'change':>8}")
for k in da:
    print(f"{k:12} {da[k]:8.4f} {db[k]:8.4f} {db[k] - da[k]:+8.4f}")
print(f"{'OVERALL':12} {oa:8.4f} {ob:8.4f} {ob - oa:+8.4f}\n")

a, b = scores(A), scores(B)
groups = {
    "tables, pages not in v1": [e for e in b if e.split("/")[0] in TABLES[1:] and overlap.get(e) == "new"],
    "tables, v1 pages": [e for e in b if e.startswith("tables/")],
}
for sub in ["forms", "fillable_forms", "text", "layout", "charts", "headings", "strikeout", "underline"]:
    groups[sub] = [e for e in b if e.startswith(sub + "/")]
random.seed(0)
for name, pages in groups.items():
    d = [b[e] - a.get(e, 0) for e in pages if e in a]
    if not d:
        continue
    boots = sorted(mean([random.choice(d) for _ in d]) for _ in range(2000))
    print(f"{name:26} {len(d):5} pages  {mean(d):+.4f} [{boots[50]:+.4f}, {boots[1950]:+.4f}]"
          f"  better {sum(x > 1e-9 for x in d):4}  worse {sum(x < -1e-9 for x in d):3}")

print("\npages that score lower on the branch, with the checked verdict:")
losses = sorted((b[e] - a[e], e) for e in b if e in a and b[e] < a[e] - 1e-9)
counts = {}
for d, e in losses:
    v = verdicts.get(e, "NOT CHECKED")
    counts[v] = counts.get(v, 0) + 1
    print(f"   {d:+.3f}  {a[e]:.3f} -> {b[e]:.3f}  {v:28}  {e}")
print("\nsummary of the losses by verdict:", counts)
