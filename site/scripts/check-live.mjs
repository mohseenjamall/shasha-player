// Gate check: the published site answers, is this page, and its CSS, images and favicon load.
// Prints "live ok" only when every assertion passes.
const SITE = 'https://mohseenjamall.github.io/shasha-player/';

const fail = (msg) => {
  console.error('live check failed: ' + msg);
  process.exit(1);
};

const res = await fetch(SITE, { cache: 'no-store' }).catch((e) => fail(e.message));
if (res.status !== 200) fail(`status ${res.status}`);
const html = await res.text();

for (const needle of ['A media player that stays out of the picture', 'id="get-it"', 'id="compare"', 'shasha-windows-x64.zip']) {
  if (!html.includes(needle)) fail(`missing "${needle}"`);
}

const refs = [...html.matchAll(/(?:href|src)="(\/shasha-player\/[^"]+\.(?:css|webp|svg|js))"/g)].map((m) => m[1]);
if (!refs.some((r) => r.endsWith('.css'))) fail('no stylesheet linked');
if (!refs.some((r) => r.endsWith('.webp'))) fail('no screenshot linked');
for (const ref of new Set(refs)) {
  const r = await fetch(new URL(ref, SITE), { cache: 'no-store' }).catch((e) => fail(e.message));
  if (r.status !== 200) fail(`${ref} -> ${r.status}`);
}
console.log(`live ok (${new Set(refs).size} files)`);
