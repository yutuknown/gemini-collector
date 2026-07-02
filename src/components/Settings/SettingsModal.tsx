import { useState } from "react";
import { useTranslation } from "../../utils/i18n";
import { useTheme } from "../../theme";
import { CloseIcon, SettingsIcon, ExportIcon } from "../Icons";
import { GeneralTab } from "./GeneralTab";
import { ExportTab } from "./ExportTab";

interface SettingsModalProps {
  onClose: () => void;
}

type TabId = "general" | "export";

export function SettingsModal({ onClose }: SettingsModalProps) {
  const { t } = useTranslation();
  const theme = useTheme();
  const [activeTab, setActiveTab] = useState<TabId>("general");

  return (
    <div
      style={{
        position: "fixed",
        inset: 0,
        zIndex: 9999,
        background: "rgba(0, 0, 0, 0.4)",
        backdropFilter: "blur(4px)",
        WebkitBackdropFilter: "blur(4px)",
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        animation: "fadeIn 0.2s ease-out"
      }}
      onClick={onClose}
    >
      <div
        style={{
          width: 700,
          height: 500,
          background: theme.appBg,
          borderRadius: 16,
          boxShadow: "0 24px 48px rgba(0, 0, 0, 0.3)",
          position: "relative",
          display: "flex",
          overflow: "hidden",
          border: `1px solid ${theme.border}`,
          animation: "slideUp 0.3s cubic-bezier(0.16, 1, 0.3, 1)"
        }}
        onClick={(e) => e.stopPropagation()}
      >
        {/* Sidebar */}
        <div style={{
          width: 220,
          background: theme.cardBg,
          borderRight: `1px solid ${theme.border}`,
          display: "flex",
          flexDirection: "column",
          padding: "24px 12px",
        }}>
          <h2 style={{ margin: "0 0 24px 12px", fontSize: 18, color: theme.text, fontWeight: 600 }}>
            {t("app.settings")}
          </h2>
          
          <div style={{ display: "flex", flexDirection: "column", gap: 4 }}>
            <TabButton 
              active={activeTab === "general"} 
              onClick={() => setActiveTab("general")}
              icon={<SettingsIcon color={activeTab === "general" ? theme.selectedText : theme.textSub} />}
              label="General"
              theme={theme}
            />
            <TabButton 
              active={activeTab === "export"} 
              onClick={() => setActiveTab("export")}
              icon={<ExportIcon spinning={false} color={activeTab === "export" ? theme.selectedText : theme.textSub} />}
              label="Export"
              theme={theme}
            />
          </div>
        </div>

        {/* Content Area */}
        <div style={{ flex: 1, display: "flex", flexDirection: "column" }}>
          <div style={{ 
            display: "flex", 
            justifyContent: "flex-end", 
            padding: "16px 16px 0 16px" 
          }}>
            <button
              onClick={onClose}
              style={{
                background: "transparent",
                border: "none",
                cursor: "pointer",
                padding: 6,
                borderRadius: 8,
                display: "flex",
                alignItems: "center",
                justifyContent: "center",
                transition: "background 0.2s"
              }}
              onMouseEnter={(e) => e.currentTarget.style.background = theme.border}
              onMouseLeave={(e) => e.currentTarget.style.background = "transparent"}
            >
              <CloseIcon color={theme.textSub} size={18} />
            </button>
          </div>

          <div style={{ flex: 1, padding: "0 32px 32px 32px", overflowY: "auto" }}>
            <h2 style={{ marginTop: 0, marginBottom: 24, fontSize: 20, color: theme.text, fontWeight: 500 }}>
              {activeTab === "general" ? "General Settings" : "Export Data"}
            </h2>
            {activeTab === "general" && <GeneralTab />}
            {activeTab === "export" && <ExportTab />}
          </div>
        </div>
      </div>
      <style>
        {`
          @keyframes fadeIn { from { opacity: 0; } to { opacity: 1; } }
          @keyframes slideUp { from { opacity: 0; transform: translateY(20px) scale(0.98); } to { opacity: 1; transform: translateY(0) scale(1); } }
        `}
      </style>
    </div>
  );
}

function TabButton({ active, onClick, icon, label, theme }: { active: boolean, onClick: () => void, icon: React.ReactNode, label: string, theme: any }) {
  return (
    <button
      onClick={onClick}
      style={{
        display: "flex",
        alignItems: "center",
        gap: 12,
        padding: "10px 12px",
        borderRadius: 8,
        background: active ? `${theme.selectedText}1A` : "transparent",
        color: active ? theme.selectedText : theme.text,
        border: "none",
        cursor: "pointer",
        fontSize: 14,
        fontWeight: active ? 500 : 400,
        textAlign: "left",
        transition: "all 0.2s"
      }}
      onMouseEnter={(e) => {
        if (!active) e.currentTarget.style.background = theme.border;
      }}
      onMouseLeave={(e) => {
        if (!active) e.currentTarget.style.background = "transparent";
      }}
    >
      <div style={{ display: "flex", alignItems: "center", justifyContent: "center", width: 16 }}>
        {icon}
      </div>
      {label}
    </button>
  );
}
