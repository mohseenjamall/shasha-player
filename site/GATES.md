# Gates: Shasha on GitHub, three builds, and its website

OWNS: site/**, .github/workflows/**, README.md

Scope: the app is pushed to GitHub, builds for Windows, macOS and Linux on every push, ships a v1.0.0 release with all three files, and has a live website in the app's own colours with working downloads.

- [x] G1: the site's download logic picks the right file per system and counts downloads correctly
  CHECK: npm test
  EXPECT: /ℹ pass 4\s+ℹ fail 0/
  EVIDENCE: automatic-evidence=v1; definition-sha256=931bcf61cb380d8fa081ab12329bcc574df34d76527dde98bd228cf5eba638f4; exit=0; EXPECT=matched; output-sha256=95e34fddc9e2e3a91c1eede358d6fa6bbc77df1c40e8ec02b88e034340266a25; output-bytes=389; shell=C:\WINDOWS\system32\cmd.exe; cwd=F:\Craft_Apps\mpc-hc64\app\site; path=be63f97dd6fd/76 entries

- [x] G2: the site builds into one static page with its screenshots
  CHECK: npm run build
  EXPECT: 1 page(s) built
  EVIDENCE: automatic-evidence=v1; definition-sha256=4651fda697340d691b120478dbb84afd7cb23bf9213801b54c015816327b7426; exit=0; EXPECT=matched; output-sha256=ea47e9b23b09c25270f25b9f20bed37bf97fca5dfe4c00637d1c93b5899d23dd; output-bytes=1968; shell=C:\WINDOWS\system32\cmd.exe; cwd=F:\Craft_Apps\mpc-hc64\app\site; path=be63f97dd6fd/76 entries

- [x] G3: the Build workflow for the newest pushed commit that changed the app passed on Windows, macOS and Linux
  CHECK: node scripts/check-ci.mjs
  EXPECT: ci ok
  EVIDENCE: automatic-evidence=v1; definition-sha256=3a282d12b3a3e128ed52e86b7566d7d13bdb92626428fa7f698df3a152484a22; exit=0; EXPECT=matched; output-sha256=ebbe98b6fcf0c866ce447ce5c8746ec3106158ef7ab427c327eaeb3267f0c0bb; output-bytes=40; shell=C:\WINDOWS\system32\cmd.exe; cwd=F:\Craft_Apps\mpc-hc64\app\site; path=be63f97dd6fd/76 entries

- [x] G4: the latest release has a non-empty build for each of the three systems
  CHECK: node scripts/check-release.mjs
  EXPECT: release ok
  EVIDENCE: automatic-evidence=v1; definition-sha256=3f04bd4eadc9bba5e21824292d3d3053a8c3ddc7540c2b60f80b85ff10634920; exit=0; EXPECT=matched; output-sha256=60f997e6017dd69d024d9a2f25156f0c7a837119cb1e60310c0693303d93b6e6; output-bytes=29; shell=C:\WINDOWS\system32\cmd.exe; cwd=F:\Craft_Apps\mpc-hc64\app\site; path=be63f97dd6fd/76 entries

- [x] G5: the website is live on GitHub Pages and its stylesheet, screenshots and icon load
  CHECK: node scripts/check-live.mjs
  EXPECT: live ok
  EVIDENCE: automatic-evidence=v1; definition-sha256=b97756651a22d8ea4f7e4a56b0efd5be83676953520512ebbd62c7fa580a32e4; exit=0; EXPECT=matched; output-sha256=e11207334a6806085e49def1546ef42acbcde09fb6c5cac035a37dddab46d86b; output-bytes=18; shell=C:\WINDOWS\system32\cmd.exe; cwd=F:\Craft_Apps\mpc-hc64\app\site; path=be63f97dd6fd/76 entries

- [x] G6: unslop review of the live page at 1440 and 390 wide finds nothing left (no gradients between hues, glows, emoji, uppercase tracked labels, hype or unverified claims; one accent; the first screen composed as a whole)
  EVIDENCE: 2026-12-05 live captures at 1440 and 390 (web_site_capture ev_aa1a0c2a and ev_a7adfe61). First pass found: empty right half and product below the fold on the first screen, a window diagram not to scale, A/B labels off their marks, shortcut cards wrapping, a blocked inlined font, a double space in the Download label; all fixed in ac89bea..e620eb2 and re-captured. Computed design: colours only from the app ramp (#0a0a0c, #16161b, #1c1c22, #373740, text #e1e1e6/#b4b4bc/#8c8c96) plus one accent #ffa83e; weights 400/500 and one 600 (wordmark); no gradient between hues (only the dark tone step inside the fit boxes and the sunset inside the real screenshot); no glow, emoji, uppercase tracked labels, exclamation marks or hype words; every comparison row backed by MPC-HC's own menus or Shasha's code, the one unbacked row removed; motion limited to a 10px rise, off under reduced motion; console clean and no failed requests on the final load (ev_91e85cc7).
