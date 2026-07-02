import { useTranslation } from "../../utils/i18n";
import { useTheme } from "../../theme";

export function GeneralTab() {
  const { language, setLanguage, t } = useTranslation();
  const theme = useTheme();

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 24, padding: "8px 0" }}>
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
        <div style={{ display: "flex", flexDirection: "column", gap: 4 }}>
          <span style={{ color: theme.text, fontSize: 15, fontWeight: 500 }}>
            {t("app.language")}
          </span>
          <span style={{ color: theme.textSub, fontSize: 13 }}>
            Change the display language
          </span>
        </div>
        <select
          value={language}
          onChange={(e) => setLanguage(e.target.value as "en" | "zh")}
          style={{
            padding: "8px 12px",
            borderRadius: 8,
            border: `1px solid ${theme.border}`,
            background: theme.appBg,
            color: theme.text,
            fontSize: 14,
            cursor: "pointer",
            outline: "none",
            minWidth: 120,
          }}
        >
          <option value="zh">{t("app.language.zh")}</option>
          <option value="en">{t("app.language.en")}</option>
        </select>
      </div>

      <div style={{ height: 1, background: theme.border, opacity: 0.5 }} />

      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
        <div style={{ display: "flex", flexDirection: "column", gap: 4 }}>
          <span style={{ color: theme.text, fontSize: 15, fontWeight: 500 }}>
            Theme Preferences
          </span>
          <span style={{ color: theme.textSub, fontSize: 13 }}>
            Switch between light and dark modes
          </span>
        </div>
        <span style={{ color: theme.textSub, fontSize: 13, fontStyle: "italic" }}>
          (Managed by System / Sidebar)
        </span>
      </div>
    </div>
  );
}
