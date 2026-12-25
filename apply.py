import re, sys, os

PATTERN = re.compile(
    r"FILE:\s*(.+?)\r?\n<<<<<<< SEARCH\r?\n(.*?)\r?\n=======\r?\n(.*?)\r?\n>>>>>>> REPLACE",
    re.DOTALL,
)

print("Paste SEARCH/REPLACE block(s), then press Ctrl+D (or Ctrl+Z on Windows):")
text = sys.stdin.read()
matches = list(PATTERN.finditer(text))

if not matches:
    print("No valid SEARCH/REPLACE blocks found.")
    sys.exit(1)

ok = 0
for m in matches:
    path, search, replace = m.group(1).strip(), m.group(2), m.group(3)
    if not os.path.exists(path):
        print(f"ERROR: File not found: {path}")
        continue
    content = open(path, "r", encoding="utf-8").read()
    count = content.count(search)
    if count == 0:
        print(f"ERROR: SEARCH block not found in {path}")
        continue
    if count > 1:
        print(f"ERROR: SEARCH block matched {count} times in {path} (be more specific)")
        continue
    new_content = content.replace(search, replace, 1)
    open(path, "w", encoding="utf-8").write(new_content)
    print(f"UPDATED: {path}")
    ok += 1

print(f"Done: {ok}/{len(matches)} block(s) applied.")
