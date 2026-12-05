import { test } from 'node:test';
import assert from 'node:assert/strict';
import { detectPlatform } from '../src/lib/detect-platform.mjs';
import { pickAsset } from '../src/lib/pick-asset.mjs';
import { sumDownloads, formatCount } from '../src/lib/sum-downloads.mjs';

const assets = ['shasha-windows-x64.zip', 'shasha-macos-arm64.tar.gz', 'shasha-linux-x64.tar.gz'].map((name) => ({ name }));

test('each platform gets its own file', () => {
  assert.equal(pickAsset(assets, 'windows').name, 'shasha-windows-x64.zip');
  assert.equal(pickAsset(assets, 'mac').name, 'shasha-macos-arm64.tar.gz');
  assert.equal(pickAsset(assets, 'linux').name, 'shasha-linux-x64.tar.gz');
});

test('no file for phones, missing builds or bad input', () => {
  assert.equal(pickAsset(assets, 'other'), undefined);
  assert.equal(pickAsset(assets.slice(0, 1), 'linux'), undefined);
  assert.equal(pickAsset(null, 'windows'), undefined);
  assert.equal(pickAsset([{ name: 'shasha-windows-x64.zip.sig' }], 'windows'), undefined);
});

test('platform detection', () => {
  assert.equal(detectPlatform({ uaPlatform: 'Windows' }), 'windows');
  assert.equal(detectPlatform({ userAgent: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 14_5)' }), 'mac');
  assert.equal(detectPlatform({ userAgent: 'Mozilla/5.0 (Macintosh)', maxTouchPoints: 5 }), 'other');
  assert.equal(detectPlatform({ userAgent: 'Mozilla/5.0 (X11; Linux x86_64)' }), 'linux');
  assert.equal(detectPlatform({ userAgent: 'Mozilla/5.0 (Linux; Android 15)' }), 'other');
  assert.equal(detectPlatform({ userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0)' }), 'other');
});

test('download count adds every asset and formats short', () => {
  const releases = [{ assets: [{ download_count: 900 }, { download_count: 350 }] }, { assets: [{ download_count: -1 }] }, {}];
  assert.equal(sumDownloads(releases), 1250);
  assert.equal(sumDownloads('nope'), 0);
  assert.equal(formatCount(999), '999');
  assert.equal(formatCount(1250), '1.3K');
  assert.equal(formatCount(2_000_000), '2M');
});
