// Total downloads across GitHub releases (each asset's `download_count`).
export function sumDownloads(releases) {
  if (!Array.isArray(releases)) return 0;
  let total = 0;
  for (const r of releases) {
    for (const a of Array.isArray(r?.assets) ? r.assets : []) {
      const n = a?.download_count;
      if (Number.isFinite(n) && n >= 0) total += n;
    }
  }
  return total;
}

// 999 -> "999", 1234 -> "1.2K", 1250000 -> "1.3M"
export function formatCount(n) {
  if (n < 1000) return String(n);
  const [v, unit] = n < 1e6 ? [n / 1e3, 'K'] : [n / 1e6, 'M'];
  return v.toFixed(1).replace(/\.0$/, '') + unit;
}
