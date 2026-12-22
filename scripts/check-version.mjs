// Fails if the three version numbers differ.
import { readFileSync } from 'node:fs';

const json = (path) => JSON.parse(readFileSync(path, 'utf8')).version;
const versions = {
  'package.json': json('package.json'),
  'src-tauri/tauri.conf.json': json('src-tauri/tauri.conf.json'),
  'Cargo.toml': /\[workspace\.package\][^[]*?version = "([^"]+)"/.exec(
    readFileSync('Cargo.toml', 'utf8'),
  )?.[1],
};
if (new Set(Object.values(versions)).size !== 1) {
  console.error('Version mismatch:', versions);
  process.exit(1);
}
console.log(`Version ${versions['package.json']}`);
