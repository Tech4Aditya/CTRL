import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const tauriArgs = process.argv.slice(2);
const targetIndex = tauriArgs.indexOf('--target');
const target = targetIndex >= 0 ? tauriArgs[targetIndex + 1] : execFileSync('rustc', ['-vV'], { encoding: 'utf8' }).match(/^host: (.+)$/m)?.[1];
if (!target) throw new Error('Could not determine the Rust target triple.');
const release = tauriArgs[0] === 'build';
const profile = release ? 'release' : 'debug';
const manifest = resolve(root, 'src-tauri', 'Cargo.toml');
const binDir = resolve(root, 'src-tauri', 'binaries');
mkdirSync(binDir, { recursive: true });
for (const name of ['ctrl-native-host', 'ctrl-app-guard']) {
  const expected = resolve(binDir, `${name}-${target}.exe`);
  if (!existsSync(expected)) copyFileSync(resolve(root, 'src-tauri', 'icons', 'icon.ico'), expected);
}
const cargoArgs = ['build', '--offline', '--bins', '--manifest-path', manifest];
if (release) cargoArgs.push('--release');
if (targetIndex >= 0) cargoArgs.push('--target', target);
execFileSync('cargo', cargoArgs, { cwd: root, stdio: 'inherit' });
const targetRoot = resolve(root, 'src-tauri', 'target', ...(targetIndex >= 0 ? [target] : []), profile);
for (const name of ['ctrl-native-host', 'ctrl-app-guard']) {
  copyFileSync(resolve(targetRoot, `${name}.exe`), resolve(binDir, `${name}-${target}.exe`));
}
execFileSync(process.execPath, [resolve(root, 'node_modules', '@tauri-apps', 'cli', 'tauri.js'), ...tauriArgs], { cwd: root, stdio: 'inherit' });
