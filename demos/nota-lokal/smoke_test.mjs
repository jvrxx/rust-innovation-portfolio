import { readFileSync } from 'node:fs';
import init, { run_app } from './pkg/nota_lokal.js';

const bytes = readFileSync(new URL('./pkg/nota_lokal_bg.wasm', import.meta.url));
const wasm = await init({
  module_or_path: bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength),
});

if (typeof run_app !== 'function' || !wasm.run_app) {
  throw new Error('WASM entry point run_app is missing');
}

console.log('Nota Lokal WASM initialized and run_app export is available.');
