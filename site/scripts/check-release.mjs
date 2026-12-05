// Gate check: the latest release has a downloadable build for each system, each with real bytes.
// Prints "release ok" only when all three files are present and non-empty.
const REPO = 'mohseenjamall/shasha-player';
const WANT = ['shasha-windows-x64.zip', 'shasha-macos-arm64.tar.gz', 'shasha-linux-x64.tar.gz'];
const fail = (msg) => {
  console.error('release check failed: ' + msg);
  process.exit(1);
};

const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, { headers: { Accept: 'application/vnd.github+json' } });
if (!res.ok) fail(`latest release -> ${res.status}`);
const rel = await res.json();
for (const name of WANT) {
  const a = (rel.assets ?? []).find((x) => x.name === name);
  if (!a) fail(`${rel.tag_name} has no ${name}`);
  if (!(a.size > 100_000)) fail(`${name} is only ${a.size} bytes`);
}
console.log(`release ok (${rel.tag_name}: ${WANT.length} files)`);
