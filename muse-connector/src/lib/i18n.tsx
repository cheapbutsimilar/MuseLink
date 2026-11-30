import { createContext, useCallback, useContext, useEffect, useMemo, type ReactNode } from "react";
import { createDiagnostic, type DiagnosticLanguage } from "@/lib/diagnostic";
import { english, japanese } from "@/lib/messages";
import { korean } from "@/lib/messages.ko";

export type Language = "zh-CN" | "en" | "ja" | "ko";
export const defaultLanguage: Language = "ko";
type Message = keyof typeof english;
export type Translate = (message: Message, ...values: (string | number)[]) => string;

const LanguageContext = createContext<Language>(defaultLanguage);
const catalogs: Record<Exclude<Language, "zh-CN">, Record<Message, string>> = { en: english, ja: japanese, ko: korean };

export function LanguageProvider({ language, children }: { language: Language; children: ReactNode }) {
  useEffect(() => {
    document.documentElement.lang = language;
    document.title = language === "zh-CN" ? "Pickle连接器" : catalogs[language]["Pickle连接器"];
  }, [language]);

  return <LanguageContext.Provider value={language}>{children}</LanguageContext.Provider>;
}

export function useLanguage() {
  const language = useContext(LanguageContext);
  const t = useCallback<Translate>((message, ...values) => {
    const pattern = language === "zh-CN" ? message : catalogs[language][message];
    return values.length ? pattern.replace(/\{(\d+)\}/g, (value, index) => String(values[Number(index)] ?? value)) : pattern;
  }, [language]);
  // 中文はバックエンドの原文をそのまま表示します。
  const format = useMemo(
    () => language === "zh-CN" ? null : createDiagnostic(language as DiagnosticLanguage, t),
    [language, t],
  );
  const diagnostic = useCallback((message: string) => format ? format(message) : message, [format]);

  return { language, t, diagnostic };
}
