
import { useTranslation } from "../utils/i18n";
import { useTheme } from "../theme";
import { CloseIcon } from "./Icons";

interface SettingsModalProps {
  onClose: () => void;
}

export function SettingsModal({ onClose }: SettingsModalProps) {
  const { language, setLanguage, t } = useTranslation();
  const theme = useTheme();

  return (
    <div
      style={{
        position: "fixed",
        inset: 0,
        zIndex: 9999,
        background: "rgba(0, 0, 0, 0.4)",
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
      }}
      onClick={onClose}
    >
      <div
        style={{
          width: 400,
          background: theme.cardBg,
          borderRadius: 12,
          padding: 24,
          boxShadow: "0 10px 30px rgba(0, 0, 0, 0.2)",
          position: "relative",
          display: "flex",
          flexDirection: "column",
          gap: 20,
        }}
        onClick={(e) => e.stopPropagation()}
      >
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
          <h2 style={{ margin: 0, fontSize: 18, color: theme.text }}>{t("app.settings")}</h2>
          <button
            onClick={onClose}
            style={{
              background: "transparent",
              border: "none",
              cursor: "pointer",
              padding: 4,
              display: "flex",
              alignItems: "center",
              justifyContent: "center",
            }}
          >
            <CloseIcon color={theme.textSub} size={18} />
          </button>
        </div>

        <div style={{ display: "flex", flexDirection: "column", gap: 12 }}>
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
            <span style={{ color: theme.text, fontSize: 14 }}>{t("app.language")}</span>
            <select
              value={language}
              onChange={(e) => setLanguage(e.target.value as "en" | "zh")}
              style={{
                padding: "6px 10px",
                borderRadius: 6,
                border: `2px solid ${theme.selectedText}`,
                background: theme.appBg,
                color: theme.text,
                fontSize: 14,
                cursor: "pointer",
                outline: "none",
              }}
            >
              <option value="zh">{t("app.language.zh")}</option>
              <option value="en">{t("app.language.en")}</option>
            </select>
          </div>
        </div>

        <div style={{ marginTop: 10, display: "flex", justifyContent: "flex-end" }}>
          <button
            onClick={onClose}
            style={{
              padding: "8px 16px",
              borderRadius: 6,
              background: theme.selectedText,
              color: "#fff",
              border: "none",
              cursor: "pointer",
              fontSize: 14,
            }}
          >
            {t("common.close")}
          </button>
        </div>
      </div>
    </div>
  );
}
