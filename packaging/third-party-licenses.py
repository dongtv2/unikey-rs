#!/usr/bin/env python3
"""Print the license texts of the crates built into the Linux binary."""
import json, pathlib, subprocess

host = subprocess.check_output(['rustc', '-vV'], text=True).split('host: ')[1].split()[0]
meta = json.loads(subprocess.check_output(
    ['cargo', 'metadata', '--locked', '--format-version', '1', '--filter-platform', host]))
used = {node['id'] for node in meta['resolve']['nodes']}
for pkg in sorted(meta['packages'], key=lambda p: p['name']):
    if pkg['id'] not in used or pkg['source'] is None:
        continue
    print(f"{'=' * 70}\n{pkg['name']} {pkg['version']} ({pkg['license']})")
    print('Authors: ' + ', '.join(pkg['authors']))
    print(f"Source: {pkg['repository']}")
    for f in sorted(pathlib.Path(pkg['manifest_path']).parent.iterdir()):
        if f.is_file() and f.name.upper().startswith(('LICENSE', 'LICENCE', 'COPYING', 'NOTICE', 'UNLICENSE')):
            print(f"--- {f.name}\n{f.read_text(errors='replace')}")
