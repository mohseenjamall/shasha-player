# Gates: Shasha on GitHub, three builds, and its website

OWNS: site/**, .github/workflows/**, README.md

Scope: the app is pushed to GitHub, builds for Windows, macOS and Linux on every push, ships a v1.0.0 release with all three files, and has a live website in the app's own colours with working downloads.

- [ ] G1: the site's download logic picks the right file per system and counts downloads correctly
  CHECK: npm test
  EXPECT: /ℹ pass 4\s+ℹ fail 0/
  CWD: site
  EVIDENCE: pending

- [ ] G2: the site builds into one static page with its screenshots
  CHECK: npm run build
  EXPECT: 1 page(s) built
  CWD: site
  EVIDENCE: pending

- [ ] G3: the Build workflow for the current commit passed on Windows, macOS and Linux
  CHECK: node site/scripts/check-ci.mjs
  EXPECT: ci ok
  EVIDENCE: pending

- [ ] G4: the latest release has a non-empty build for each of the three systems
  CHECK: node site/scripts/check-release.mjs
  EXPECT: release ok
  EVIDENCE: pending

- [ ] G5: the website is live on GitHub Pages and its stylesheet, screenshots and icon load
  CHECK: node site/scripts/check-live.mjs
  EXPECT: live ok
  EVIDENCE: pending

- [ ] G6: unslop review of the live page at 1440 and 390 wide finds nothing left (no gradients between hues, glows, emoji, uppercase tracked labels, hype or unverified claims; one accent; the first screen composed as a whole)
  EVIDENCE: pending
