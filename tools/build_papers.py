#!/usr/bin/env python3
"""Writes content/llama/papers.md from the llama repo's paper archive index.

Usage: python3 tools/build_papers.py <path to research-handover/references/papers-20261207/README.md>
Papers are linked to arXiv (abstract and PDF), not copied: their licences vary and the archive is 117 MB.
"""
import re
import sys
from collections import OrderedDict
from pathlib import Path

src = Path(sys.argv[1]).read_text()
rows = lambda block: [[c.strip() for c in l.strip().strip('|').split('|')] for l in block.splitlines() if l.startswith('|') and not l.startswith('| ---')][1:]
sec = re.split(r'\n## ', src)
first = rows(sec[0])
third = rows(sec[1])
reread = rows(sec[2])

topic, title, tag = {}, {}, {}
for r in first:
    topic[r[0]] = r[2]; title[r[0]] = r[1]
for r in third:
    topic[r[0]] = r[2]; title[r[0]] = r[1]; tag[r[0]] = r[3]
for r in reread:
    k = r[0].split()[0]
    tag[k] = r[1]

PLAIN = {'Rule': 'A rule we follow', 'Later': 'Maybe later', 'No': 'Not for us', 'Reference': 'Background reading',
         'Park': 'Parked', 'Do': 'Worth doing', 'Ready': 'Ready to use'}
def verdict(t):
    m = re.match(r'(Rule \+ reference|Rule \+ an hours-sized test|Rule/reference|Reference \+ rules|Rule \+ reference|Later, low|[A-Za-z]+)(.*)', t)
    head, rest = m.group(1), m.group(2).strip()
    key = head.split()[0].strip(',/+')
    label = PLAIN.get(key, key)
    if head.startswith('Later, low'): label = 'Maybe later, low priority'
    rest = rest.strip('();:, ').replace(')', '').replace('(', '- ')
    return label, rest

MERGE = {'Compression (ternary)': 'Compression', 'Qwen 4 / offloading': 'Big models on small cards',
         'Qwen 4 / sparse attention': 'Long conversations', 'Qwen 4 / hybrid models': 'Hybrid and new model types',
         'New model types': 'Hybrid and new model types', 'Linear-memory models': 'Hybrid and new model types',
         'Testing': 'Testing and measuring', 'Non-NVIDIA reality check': 'Testing and measuring', 'Qwen 4': 'Hybrid and new model types'}
for k in topic:
    topic[k] = MERGE.get(topic[k], topic[k])
groups = OrderedDict()
for k in title:
    groups.setdefault(topic[k], []).append(k)
out = ['+++', 'title = "Research papers"', 'kind = "Reading"',
       'tagline = "The papers behind our plans, each linked to its source."', 'status = "69 papers"', 'order = 6', '+++',
       'In early December 2026 we read 69 research papers, plus the paper behind the Strata engine, looking for ideas that could make local models faster on a 12 GB Intel card. Every paper below links to its home on arXiv, where you can read the abstract or download the PDF. We link rather than copy, because each paper belongs to its authors. Their speed figures were mostly measured on NVIDIA hardware, not ours.',
       'After each title is our verdict, taken from reading the whole paper. These verdicts feed the ideas on the [roadmap](/llama/next).', '']
for t, ks in groups.items():
    out += [f'## {t}', '']
    for k in ks:
        label, rest = verdict(tag.get(k, 'Reference'))
        ti = title[k].replace('*', '')
        out.append(f'- [{ti}](https://arxiv.org/abs/{k}) *{label}{": " + rest if rest else ""}* [arXiv {k}](https://arxiv.org/abs/{k}) [PDF](https://arxiv.org/pdf/{k})')
    out.append('')
out += ['## Strata', '',
        '- [Strata: the engine\'s own paper](https://github.com/Niko1221/Strata) *Background reading: design of its expert cache; its numbers are from NVIDIA cards* [Source on GitHub](https://github.com/Niko1221/Strata/tree/main/docs/paper)', '']
Path(__file__).resolve().parent.parent.joinpath('content/llama/papers.md').write_text('\n'.join(out))
print(sum(len(v) for v in groups.values()) + 1, 'entries,', len(groups) + 1, 'groups')
