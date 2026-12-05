// The release file for a platform, named as the Build workflow packages them
// (shasha-windows-x64.zip, shasha-macos-arm64.tar.gz, shasha-linux-x64.tar.gz).
const PATTERNS = {
  windows: /^shasha-windows-x64\.zip$/,
  mac: /^shasha-macos-arm64\.tar\.gz$/,
  linux: /^shasha-linux-x64\.tar\.gz$/,
};

export function pickAsset(assets, platform) {
  const re = PATTERNS[platform];
  if (!re || !Array.isArray(assets)) return undefined;
  return assets.find((a) => re.test(a?.name ?? ''));
}
