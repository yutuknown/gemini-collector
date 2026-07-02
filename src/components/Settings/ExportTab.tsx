import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

import { useTheme } from "../../theme";
import { CheckIcon, SpinnerIcon, ExportIcon } from "../Icons";

const AVAILABLE_FORMATS = [
  { id: "csv", label: "CSV Format" },
  { id: "md", label: "Markdown (.md)" },
  { id: "json", label: "JSON (Pretty)" },
  { id: "jsonl", label: "JSONL (Raw Data)" },
  { id: "txt", label: "Plain Text (.txt)" },
];

export function ExportTab() {
  const theme = useTheme();
  
  const [selectedFormats, setSelectedFormats] = useState<string[]>(["md", "csv"]);
  const [isExporting, setIsExporting] = useState(false);
  const [exportMessage, setExportMessage] = useState("");

  const toggleFormat = (id: string) => {
    setSelectedFormats((prev) => 
      prev.includes(id) ? prev.filter(f => f !== id) : [...prev, id]
    );
  };

  const handleSelectAll = () => {
    if (selectedFormats.length === AVAILABLE_FORMATS.length) {
      setSelectedFormats([]);
    } else {
      setSelectedFormats(AVAILABLE_FORMATS.map(f => f.id));
    }
  };

  const handleExport = async () => {
    if (selectedFormats.length === 0) {
      setExportMessage("Please select at least one format.");
      return;
    }
    
    setIsExporting(true);
    setExportMessage("");
    
    try {
      const res = await invoke<string>("export_bulk_multi_format", {
        formats: selectedFormats,
      });
      const parsed = JSON.parse(res);
      setExportMessage(`Export successful! Saved to: ${parsed.zipPath}`);
    } catch (err: any) {
      setExportMessage(`Export failed: ${err}`);
    } finally {
      setIsExporting(false);
    }
  };

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 24, padding: "8px 0" }}>
      <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
        <h3 style={{ margin: 0, fontSize: 16, color: theme.text, fontWeight: 500 }}>
          Bulk Export
        </h3>
        <p style={{ margin: 0, fontSize: 13, color: theme.textSub, lineHeight: 1.5 }}>
          Export all your conversations in multiple formats simultaneously. 
          The selected formats will be packaged into a single ZIP archive.
        </p>
      </div>

      <div style={{ display: "flex", flexDirection: "column", gap: 12 }}>
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
          <span style={{ fontSize: 14, color: theme.text, fontWeight: 500 }}>Select Formats</span>
          <button
            onClick={handleSelectAll}
            style={{
              background: "none",
              border: "none",
              color: theme.selectedText,
              cursor: "pointer",
              fontSize: 13,
              padding: 0
            }}
          >
            {selectedFormats.length === AVAILABLE_FORMATS.length ? "Deselect All" : "Select All"}
          </button>
        </div>

        <div style={{ 
          display: "flex", 
          flexDirection: "column", 
          gap: 8, 
          background: theme.cardBg,
          padding: 12,
          borderRadius: 8,
          border: `1px solid ${theme.border}`
        }}>
          {AVAILABLE_FORMATS.map((fmt) => {
            const isSelected = selectedFormats.includes(fmt.id);
            return (
              <label 
                key={fmt.id} 
                onClick={(e) => {
                  e.preventDefault();
                  toggleFormat(fmt.id);
                }}
                style={{ 
                  display: "flex", 
                  alignItems: "center", 
                  gap: 12, 
                  cursor: "pointer",
                  padding: "6px 4px"
                }}
              >
                <div style={{
                  width: 18,
                  height: 18,
                  borderRadius: 4,
                  border: `2px solid ${isSelected ? theme.selectedText : theme.textSub}`,
                  background: isSelected ? theme.selectedText : "transparent",
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "center",
                  transition: "all 0.2s"
                }}>
                  {isSelected && <CheckIcon color="#fff" />}
                </div>
                <span style={{ color: theme.text, fontSize: 14 }}>{fmt.label}</span>
              </label>
            );
          })}
        </div>
      </div>

      <div style={{ display: "flex", flexDirection: "column", gap: 12, marginTop: 8 }}>
        <button
          onClick={handleExport}
          disabled={isExporting || selectedFormats.length === 0}
          style={{
            display: "flex",
            alignItems: "center",
            justifyContent: "center",
            gap: 8,
            padding: "12px 20px",
            borderRadius: 8,
            background: (isExporting || selectedFormats.length === 0) ? theme.border : theme.selectedText,
            color: (isExporting || selectedFormats.length === 0) ? theme.textSub : "#fff",
            border: "none",
            cursor: (isExporting || selectedFormats.length === 0) ? "not-allowed" : "pointer",
            fontSize: 14,
            fontWeight: 500,
            transition: "background 0.2s",
          }}
        >
          {isExporting ? <SpinnerIcon color={theme.textSub} /> : <ExportIcon spinning={false} color="#fff" />}
          {isExporting ? "Exporting..." : "Start Bulk Export"}
        </button>

        {exportMessage && (
          <div style={{ 
            fontSize: 13, 
            color: exportMessage.includes("failed") ? "#ef4444" : "#10b981",
            textAlign: "center"
          }}>
            {exportMessage}
          </div>
        )}
      </div>
    </div>
  );
}
