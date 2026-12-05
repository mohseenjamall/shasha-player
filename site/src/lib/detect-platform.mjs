// Which desktop build suits the visitor: 'windows' | 'mac' | 'linux' | 'other'.
// Phones, tablets and ChromeOS get 'other' (Shasha has no build for them).
export function detectPlatform({ uaPlatform = '', userAgent = '', maxTouchPoints = 0 } = {}) {
  const ua = String(userAgent).toLowerCase();
  const p = String(uaPlatform || userAgent).toLowerCase();
  if (/iphone|ipad|ipod|android|cros/.test(ua) || /cros|chrome os/.test(p)) return 'other';
  if (/win/.test(p)) return 'windows';
  if (/mac/.test(p)) return maxTouchPoints > 1 ? 'other' : 'mac'; // iPadOS reports itself as a Mac
  if (/linux|x11/.test(p)) return 'linux';
  return 'other';
}
