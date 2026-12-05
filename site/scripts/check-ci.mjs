// Gate check: the Build workflow passed on Windows, macOS and Linux for the newest commit that
// changed the app (site-only commits don't start a build). Prints "ci ok" only when all three
// build jobs of that exact commit succeeded.
import { execFileSync } from 'node:child_process';

const REPO = 'mohseenjamall/shasha-player';
const fail = (msg) => {
  console.error('ci check failed: ' + msg);
  process.exit(1);
};

const sha = execFileSync('git', ['log', '-1', '--format=%H', '--', ':/', ':(top,exclude)site', ':(top,exclude).github/workflows/site.yml'], { encoding: 'utf8' }).trim();
if (!/^[0-9a-f]{40}$/.test(sha)) fail('no app commit found');
const unpushed = execFileSync('git', ['branch', '-r', '--contains', sha], { encoding: 'utf8' });
if (!unpushed.includes('origin/main')) fail(`${sha.slice(0, 7)} is not on origin/main`);
const api = (path) =>
  fetch(`https://api.github.com/repos/${REPO}/${path}`, { headers: { Accept: 'application/vnd.github+json' } }).then((r) =>
    r.ok ? r.json() : fail(`${path} -> ${r.status}`),
  );

const { workflow_runs: runs = [] } = await api(`actions/workflows/build.yml/runs?head_sha=${sha}&per_page=5`);
const run = runs.find((r) => r.event === 'push');
if (!run) fail(`no Build run for ${sha.slice(0, 7)} yet`);
if (run.status !== 'completed') fail(`run ${run.id} is ${run.status}`);

const { jobs = [] } = await api(`actions/runs/${run.id}/jobs`);
for (const os of ['windows', 'macos', 'ubuntu']) {
  const job = jobs.find((j) => j.name.includes(os));
  if (!job) fail(`no ${os} job`);
  if (job.conclusion !== 'success') fail(`${os} job ${job.conclusion}`);
}
console.log(`ci ok (${sha.slice(0, 7)}: windows, macos, ubuntu)`);
