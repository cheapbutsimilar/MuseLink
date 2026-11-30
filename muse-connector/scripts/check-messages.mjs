#!/usr/bin/env node
/**
 * Guard the user-facing text contract between the Rust backend and the UI catalogs.
 *
 * The backend writes its user-facing sentences in Chinese (the project's source
 * language) and the React layer translates them in `diagnostic()`. A sentence the
 * catalog doesn't know is shown to the user unchanged, which is how Chinese errors
 * leaked into the Korean UI. This check fails when a backend sentence has no entry.
 *
 * - Rust strings that the backend localizes itself (tray menu labels, the window
 *   title, native dialog titles) are listed in `message-allowlist.txt`.
 * - Test modules (`#[cfg(test)]`) are skipped: their strings are fixtures.
 */
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const rustRoot = join(root, "src-tauri", "src");
const allowlistPath = join(root, "scripts", "message-allowlist.txt");
const catalogFiles = {
  en: [join(root, "src", "lib", "messages.ts"), "english"],
  ja: [join(root, "src", "lib", "messages.ts"), "japanese"],
  ko: [join(root, "src", "lib", "messages.ko.ts"), "korean"],
};
const CJK = /[\u4e00-\u9fff]/;

function walk(dir) {
  return readdirSync(dir).flatMap(name => {
    const full = join(dir, name);
    return statSync(full).isDirectory() ? walk(full) : full.endsWith(".rs") ? [full] : [];
  });
}

function stripTestModules(source) {
  let out = "";
  let index = 0;
  for (;;) {
    const marker = source.indexOf("#[cfg(test)]", index);
    if (marker < 0) {
      out += source.slice(index);
      return out;
    }
    out += source.slice(index, marker);
    const open = source.indexOf("{", marker);
    let depth = 0;
    let cursor = open;
    while (cursor < source.length) {
      if (source[cursor] === "{") depth += 1;
      else if (source[cursor] === "}" && --depth === 0) break;
      cursor += 1;
    }
    index = cursor + 1;
  }
}

function stringLiterals(source) {
  const found = [];
  const pattern = /"((?:[^"\\]|\\.)*)"/g;
  let match;
  while ((match = pattern.exec(source))) found.push(match[1]);
  return found;
}

function catalogKeys([path, name]) {
  const source = readFileSync(path, "utf8");
  const start = source.indexOf(`export const ${name}`);
  const end = source.indexOf("\n}", start);
  const body = source.slice(start, end);
  const keys = new Map();
  const pattern = /^\s*"((?:[^"\\]|\\.)*)"\s*:\s*"((?:[^"\\]|\\.)*)"/gm;
  let match;
  while ((match = pattern.exec(body))) keys.set(match[1], match[2]);
  return keys;
}

const allowlist = new Set(
  readFileSync(allowlistPath, "utf8")
    .split("\n")
    .map(line => line.replace(/\r$/, ""))
    .filter(line => line.trim() && !line.trimStart().startsWith("#")),
);

const catalogs = Object.fromEntries(Object.entries(catalogFiles).map(([lang, spec]) => [lang, catalogKeys(spec)]));
const problems = [];

// 1. Every backend sentence must have a catalog entry.
const seen = new Map();
for (const file of walk(rustRoot)) {
  const source = stripTestModules(readFileSync(file, "utf8")).replace(/^\s*\/\/.*$/gm, "");
  for (const literal of stringLiterals(source)) {
    if (!CJK.test(literal)) continue;
    if (!seen.has(literal)) seen.set(literal, new Set());
    seen.get(literal).add(file.slice(root.length + 1));
  }
}
for (const [literal, files] of seen) {
  if (allowlist.has(literal)) continue;
  for (const lang of ["en", "ja", "ko"]) {
    if (!catalogs[lang].has(literal)) {
      problems.push(`${lang}: missing key from ${[...files].join(", ")} -> ${literal}`);
    }
  }
}

// 2. Placeholders must line up, otherwise a translated sentence loses a value.
const placeholders = text => (text.match(/\{[^{}]*\}/g) ?? []).length;
for (const [key, en] of catalogs.en) {
  for (const lang of ["ja", "ko"]) {
    const value = catalogs[lang].get(key);
    if (value === undefined) {
      problems.push(`${lang}: key not translated -> ${key}`);
      continue;
    }
    if (placeholders(key) !== placeholders(value)) {
      problems.push(`${lang}: placeholder count differs -> ${key}`);
    }
    // 日本語は漢字を含むため、訳し残しの判定は英語と韓国語だけで行います。
    if (lang !== "ja" && CJK.test(value)) problems.push(`${lang}: translation still contains Chinese -> ${key}`);
  }
  if (placeholders(key) !== placeholders(en)) problems.push(`en: placeholder count differs -> ${key}`);
}

if (problems.length) {
  console.error(`message check failed (${problems.length}):`);
  for (const problem of problems.slice(0, 60)) console.error(`  ${problem}`);
  if (problems.length > 60) console.error(`  … ${problems.length - 60} more`);
  process.exit(1);
}
console.log(`message check passed: ${seen.size} backend strings, ${catalogs.en.size} catalog keys`);
