"""Summarize Soho JSONL output with the Python standard library."""
import csv
import json
from pathlib import Path
from statistics import median
import sys

def read(name):
    p = Path(name + ".log")
    return [json.loads(x) for x in p.read_text(encoding="utf-8-sig").splitlines() if x.strip()] if p.exists() else []

def chart(rows, key, title, unit, scale):
    values = [r[key] / scale for r in rows]
    top = max(values) or 1
    bars = []
    for i, (row, value) in enumerate(zip(rows, values)):
        x = 56 + i * 810 / len(rows)
        h = value * 170 / top
        bars.append(f'<rect x="{x:.2f}" y="{210-h:.2f}" width="{780/len(rows):.2f}" height="{h:.2f}" fill="#137970"><title>#{i+1} {value:.2f} {unit}</title></rect>')
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 900 245"><rect width="900" height="245" fill="#f3f8f6"/><g fill="#203044" font-family="sans-serif"><text x="15" y="23">{title} ({unit})</text><text x="4" y="46">{top:.1f}</text><text x="32" y="210">0</text><text x="56" y="232">First snapshot</text><text x="750" y="232">Last snapshot</text></g>{"".join(bars)}</svg>'

def main():
    out = Path("reports")
    out.mkdir(exist_ok=True)
    imports = read("import")
    times = read("timing")
    trials = read("trial")
    audit = {r["id"]:r for r in read("audit")}
    if len({r["id"] for r in imports}) != len(imports):
        sys.exit("duplicate import IDs")
    rows = []
    for r in imports:
        runs = [t for t in times if t["id"] == r["id"]]
        if not runs:
            continue
        row = dict(r, **{k:v for k,v in runs[0].items() if k != "rep"})
        row.update(audit.get(r["id"],{}))
        row["increment"] = sum(row[k] for k in ("new_bytes","metadata","parity"))
        row["ingest_MB_s"] = row["input"]/row["seconds"]/1e6
        row["restore_MB_s"] = row["world"]/row["restore"]/1e6
        row["all_seconds"] = [t["restore"] for t in runs]
        rows.append(row)
    if not rows:
        sys.exit("Waiting for both import.log and timing.log")
    with (out/"worlds.csv").open("w", newline="", encoding="utf-8") as f:
        writer=csv.DictWriter(f, fieldnames=list(dict.fromkeys(k for r in rows for k in r)))
        writer.writeheader()
        writer.writerows(rows)
    (out/"results.json").write_text(json.dumps(dict(worlds=rows,trials=trials,same_drive=read("restore"),memory=read("memory")),indent=2))
    (out/"growth.svg").write_text(chart(rows,"total","Cumulative size including redundancy","GB",1e9))
    (out/"restore.svg").write_text(chart(rows,"restore","First restore of each world","seconds",1))
    original = sum(r["input"] for r in rows)
    total = sum(r["increment"] for r in rows)
    durations = sorted(r["restore"] for r in rows)
    text = [
        "# Soho benchmark", "",
        f'{len(rows)} of {len(imports)} imports measured. {original/1e9:.3f} GB of ZIP input used {total/1e9:.3f} GB including redundancy ({100*(1-total/original):.2f}% saved).',
        f'Median rebuild {median(durations):.2f} s, range {min(durations):.2f} to {max(durations):.2f} s. Total ingest time {sum(r["seconds"] for r in rows)/60:.1f} minutes.',
        "", "First rebuild per snapshot to a separate drive, using the loaded index. Includes file hashing and buffered output. Comparison and cleanup excluded. Imports and restores may overlap. OS cache was not flushed. GB and MB use decimal units.",
        "", "![Growth](growth.svg)", "", "![Restore times](restore.svg)", "",
        "|Snapshot|ZIP GB|World GB|Added MB|Total GB|Backup s|Rebuild s|Compared against|",
        "|---|---:|---:|---:|---:|---:|---:|---|"]
    for r in rows:
        comparison = "folder" if r["folder"] and not r["differences"] else "ZIP"
        if r["differences"]:
            comparison += f' ({r["differences"]} folder discrepancies)'
        text.append(f'|{r["id"]}|{r["input"]/1e9:.3f}|{r["world"]/1e9:.3f}|{r["increment"]/1e6:.2f}|{r["total"]/1e9:.3f}|{r["seconds"]:.2f}|{r["restore"]:.2f}|{comparison}|')
    if trials:
        text.extend(["","## Changed region sample", "", "Incremental payload only, per region pair. Includes delta base reference costs. Excludes packs, parity and manifests. Each strategy falls back to full objects if needed.", "", "|Trial|Regions|Whole bytes|Whole Zstd|Chunks|Chunks Zstd|Binary|NBT|Adaptive|", "|---|---:|---:|---:|---:|---:|---:|---:|---:|"])
        for i,t in enumerate(trials):
            text.append(f'|{i+1}|{t["sample"]}|{t["whole"]}|{t["whole_zstd"]}|{t["chunk"]}|{t["chunk_zstd"]}|{t["binary"]}|{t["nbt"]}|{t["adaptive"]}|')
    (out/"summary.md").write_text("\n".join(text)+"\n", encoding="utf-8")
    print("\n".join(text[:4]))

if __name__ == "__main__":
    main()
