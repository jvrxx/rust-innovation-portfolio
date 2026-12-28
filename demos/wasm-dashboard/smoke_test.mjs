// Smoke test: memuat wasm_dashboard.js + wasm_dashboard_bg.wasm di Node.js
// untuk memverifikasi glue code wasm-bindgen dan binary wasm valid.
import { readFileSync } from 'node:fs';
import init, { run_app } from './wasm_dashboard.js';

const bytes = readFileSync(new URL('./wasm_dashboard_bg.wasm', import.meta.url));
const ab = bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength);

const wasm = await init({ module_or_path: ab });
const exports = Object.keys(wasm).filter((k) => !k.startsWith('__wbg'));
console.log('✅ init() sukses — semua import wasm-bindgen resolve');
console.log('✅ exports wasm:', exports.join(', '));
console.log('✅ run_app:', typeof run_app);
