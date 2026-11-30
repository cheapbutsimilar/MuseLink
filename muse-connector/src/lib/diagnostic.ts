import { english, japanese } from "@/lib/messages";
import { korean } from "@/lib/messages.ko";

/** `diagnostic()` が扱う言語。中文はバックエンドの原文をそのまま返します。 */
export type DiagnosticLanguage = "en" | "ja" | "ko";
type Message = keyof typeof english;
export type DiagnosticTranslate = (message: Message, ...values: (string | number)[]) => string;

const catalogs: Record<DiagnosticLanguage, Record<Message, string>> = { en: english, ja: japanese, ko: korean };

/** 組み立てられた文を分割して訳すときの言語別の区切り記号。 */
const separators: Record<DiagnosticLanguage, { colon: string; semicolon: string }> = {
  en: { colon: ": ", semicolon: "; " },
  ja: { colon: "：", semicolon: "；" },
  ko: { colon: ": ", semicolon: "; " },
};

const placeholder = /\{[^{}]*\}/g;
const hasPlaceholder = /\{[^{}]*\}/;
const escapeRegExp = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/**
 * Rust バックエンドは `format!` で文を組み立てて返すため（例: `切换失败：{e}；{}`）、
 * 文そのものがカタログのキーになります。`{...}` の位置を順に捕まえる正規表現で
 * 同じ文を見つけて訳し、捕まえた値（入れ子になったエラー文）は再帰的に訳します。
 */
function templateOf(key: string) {
  let source = "";
  let last = 0;
  for (const match of key.matchAll(placeholder)) {
    const index = match.index ?? 0;
    source += escapeRegExp(key.slice(last, index));
    source += "([\\s\\S]*?)";
    last = index + match[0].length;
  }
  return new RegExp(`^${source}${escapeRegExp(key.slice(last))}$`);
}

/** 本文の長いキーを先に試し、短い一般的な言い回しが先に当たらないようにします。 */
const templates: { key: Message; pattern: RegExp }[] = (Object.keys(english) as Message[])
  .filter(key => hasPlaceholder.test(key))
  .sort((a, b) => b.replace(placeholder, "").length - a.replace(placeholder, "").length)
  .map(key => ({ key, pattern: templateOf(key) }));

/**
 * バックエンドの文を画面の言語に訳す関数を作ります。
 * 完全一致 → 組み立て文のテンプレート照合 → 区切り記号ごとの分割、の順に試します。
 */
export function createDiagnostic(language: DiagnosticLanguage, t: DiagnosticTranslate) {
  return function formatDiagnostic(message: string): string {
    const text = message.trim();
    if (!text) return message;
    if (Object.prototype.hasOwnProperty.call(catalogs[language], text)) return t(text as Message);
    for (const { key, pattern } of templates) {
      const match = pattern.exec(text);
      // 入れ子の文が持つ末尾の句点は落とし、句読点はテンプレート側で付けます
      // （「…try again..」のような二重の句点を避けるため）。
      if (match) {
        const values = match.slice(1).map(part => formatDiagnostic(part));
        // 途中の値の末尾の句点だけを落とし、句読点はテンプレート側で付けます
        // （「…try again..」のような二重の句点を避けるため）。最後の値はそのまま残します。
        return t(key, ...values.map((value, index) => index < values.length - 1 ? value.replace(/[.。]\s*$/, "") : value));
      }
    }
    // 区切り記号でつないだ文は、すべての断片が訳せたときだけつなぎ直します
    // （一部だけ訳された半端な文を作らないため）。
    const parts = text.split(/([：；])/);
    if (parts.length > 2) {
      let changed = false;
      const rendered = parts.map(part => {
        if (part === "：") return separators[language].colon;
        if (part === "；") return separators[language].semicolon;
        const value = formatDiagnostic(part);
        if (value !== part) changed = true;
        return value;
      });
      const fullyTranslated = parts
        .filter(part => part !== "：" && part !== "；")
        .every(word => formatDiagnostic(word) !== word);
      if (changed && fullyTranslated) return rendered.join("");
    }
    return message;
  };
}
