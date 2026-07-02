import { createContext, useContext, useState, useEffect, ReactNode } from "react";

type SupportedLanguage = "en" | "zh";

// --- Dictionaries ---
const zh = {
  // Common
  "common.cancel": "取消",
  "common.confirm": "确认",
  "common.close": "关闭",
  "common.continue": "继续",
  "common.stop": "终止",
  
  // App / Settings
  "app.settings": "设置",
  "app.language": "语言",
  "app.language.en": "English",
  "app.language.zh": "简体中文",
  "app.darkMode": "切换到暗色模式",
  "app.lightMode": "切换到亮色模式",
  "app.importZip": "导入 ZIP 压缩包",

  // TopBar
  "topbar.imageCount": "图片 {count}",
  "topbar.videoCount": "视频 {count}",
  "topbar.createdAt": "创建于 {time}",
  "topbar.expandSidebar": "展开侧边栏",
  "topbar.collapseSidebar": "收起侧边栏",
  "topbar.clearConversation": "清除当前对话内容",
  "topbar.openInBrowser": "在浏览器中打开",
  "topbar.logout": "退出账号",

  // Sidebar
  "sidebar.searchPlaceholder": "搜索对话内容...",
  "sidebar.searchEmpty": "无匹配结果",
  "sidebar.searching": "搜索中...",
  "sidebar.searchHint": "输入关键词搜索对话内容",
  "sidebar.history": "对话历史",
  "sidebar.searchTooltip": "搜索对话内容",
  "sidebar.importTooltip": "导入 ZIP 压缩包到当前账号",
  "sidebar.exportTooltip": "导出当前账号数据",
  "sidebar.clearDataTooltip": "清空当前账号数据",
  "sidebar.emptyList": "暂无列表数据，点击底部列表同步按钮拉取",
  
  "sidebar.sort.countDesc": "数量↓",
  "sidebar.sort.mediaDesc": "媒体↓",
  "sidebar.sort.createdDesc": "创建↓",
  "sidebar.sort.updatedDesc": "最新↓",
  
  "sidebar.sortTooltip.countDesc": "当前按数量倒序（消息条数），点击切换为按媒体数量倒序",
  "sidebar.sortTooltip.mediaDesc": "当前按媒体数量倒序，点击切换为按创建时间新到旧",
  "sidebar.sortTooltip.createdDesc": "当前按创建时间新到旧，点击切换为按更新时间新到旧",
  "sidebar.sortTooltip.updatedDesc": "当前按更新时间新到旧，点击切换为按数量倒序（消息条数）",
  
  "sidebar.syncList": "同步列表",
  "sidebar.syncListStop": "点击终止列表同步",
  "sidebar.syncFull": "完全同步（先列表后逐会话）",
  "sidebar.syncFullStop": "点击终止完全同步",
  "sidebar.syncIncomplete": "列表同步未完成",
  
  "sidebar.stopSyncPrompt": "终止同步？",
  
  "sidebar.ctx.delete": "删除此对话",
  
  "sidebar.conv.remoteDeleted": "该会话在远端已不存在",
  "sidebar.conv.failedData": "该会话存在失败数据（通常是媒体下载失败）",
  "sidebar.conv.messageCount": "{count} 条",
  "sidebar.conv.copyId": "复制对话 ID",
  "sidebar.conv.copied": "已复制",
  "sidebar.conv.syncConv": "同步此对话",

  // ChatView
  "chat.syncing": "正在同步对话详细内容...",
  "chat.selectConv": "在左侧选择对话以查看内容",
  "chat.syncFailed": "同步此对话失败：{error}",
  "chat.emptyMessages": "此对话暂无消息内容",
  "chat.copyCode": "复制",
  "chat.codeCopied": "已复制",
  "chat.openDeepResearch": "查看调研详情",
  "chat.downloadFailed": "下载失败",
  "chat.notDownloaded": "未下载",
  
  // AccountPicker
  "account.title": "选择要使用的账号",
  "account.recheck": "重新检测账号",
  "account.noDataTitle": "未找到本地账号数据。",
  "account.noDataDesc": "请点击下方按钮登录 Google 账号。",
  "account.autoImportDesc": "应用已自动尝试从本地浏览器 Cookies 导入账号。\n请确认已在 Chrome 登录 Gemini 后重新打开应用。",
  "account.login": "登录 Google 账号",
  "account.waitingLogin": "正在等待登录...",
  "account.diagnostics": "诊断信息",
  "account.convCount": "{count} 条对话",
  "account.notSynced": "未同步",

  // ResearchDetailModal
  "research.defaultTitle": "研究报告",
  "research.charCount": "{count} 字",
  "research.tabProgress": "调研过程",
  "research.tabReport": "研究报告",
  
  // App Toasts / Errors
  "app.syncConvFailed": "同步单对话失败: {error}",
  "app.searchFailed": "搜索失败: {error}",
  "app.copyFailed": "复制对话 ID 失败: {error}",
  "app.deleteAccountConfirm": "清空账号",
  "app.deleteAccountPrompt": "确定要清空账号 {name} 的所有本地数据吗？\n此操作不可恢复。",
};

const en: Record<keyof typeof zh, string> = {
  // Common
  "common.cancel": "Cancel",
  "common.confirm": "Confirm",
  "common.close": "Close",
  "common.continue": "Continue",
  "common.stop": "Stop",

  // App / Settings
  "app.settings": "Settings",
  "app.language": "Language",
  "app.language.en": "English",
  "app.language.zh": "简体中文",
  "app.darkMode": "Switch to Dark Mode",
  "app.lightMode": "Switch to Light Mode",
  "app.importZip": "Import ZIP Archive",

  // TopBar
  "topbar.imageCount": "Images: {count}",
  "topbar.videoCount": "Videos: {count}",
  "topbar.createdAt": "Created {time}",
  "topbar.expandSidebar": "Expand Sidebar",
  "topbar.collapseSidebar": "Collapse Sidebar",
  "topbar.clearConversation": "Clear current conversation",
  "topbar.openInBrowser": "Open in Browser",
  "topbar.logout": "Logout",

  // Sidebar
  "sidebar.searchPlaceholder": "Search conversations...",
  "sidebar.searchEmpty": "No matching results",
  "sidebar.searching": "Searching...",
  "sidebar.searchHint": "Enter keywords to search conversations",
  "sidebar.history": "History",
  "sidebar.searchTooltip": "Search conversation content",
  "sidebar.importTooltip": "Import ZIP to current account",
  "sidebar.exportTooltip": "Export current account data",
  "sidebar.clearDataTooltip": "Clear current account data",
  "sidebar.emptyList": "No list data, click the sync button below to fetch",
  
  "sidebar.sort.countDesc": "Count↓",
  "sidebar.sort.mediaDesc": "Media↓",
  "sidebar.sort.createdDesc": "Created↓",
  "sidebar.sort.updatedDesc": "Updated↓",
  
  "sidebar.sortTooltip.countDesc": "Current: Count DESC. Click to sort by Media DESC",
  "sidebar.sortTooltip.mediaDesc": "Current: Media DESC. Click to sort by Created New->Old",
  "sidebar.sortTooltip.createdDesc": "Current: Created New->Old. Click to sort by Updated New->Old",
  "sidebar.sortTooltip.updatedDesc": "Current: Updated New->Old. Click to sort by Count DESC",
  
  "sidebar.syncList": "Sync List",
  "sidebar.syncListStop": "Stop List Sync",
  "sidebar.syncFull": "Full Sync (List then conversations)",
  "sidebar.syncFullStop": "Stop Full Sync",
  "sidebar.syncIncomplete": "List Sync Incomplete",
  
  "sidebar.stopSyncPrompt": "Stop syncing?",
  
  "sidebar.ctx.delete": "Delete Conversation",
  
  "sidebar.conv.remoteDeleted": "Conversation no longer exists remotely",
  "sidebar.conv.failedData": "Conversation contains failed data (usually media download failed)",
  "sidebar.conv.messageCount": "{count} msgs",
  "sidebar.conv.copyId": "Copy ID",
  "sidebar.conv.copied": "Copied",
  "sidebar.conv.syncConv": "Sync Conversation",

  // ChatView
  "chat.syncing": "Syncing conversation details...",
  "chat.selectConv": "Select a conversation on the left to view contents",
  "chat.syncFailed": "Failed to sync conversation: {error}",
  "chat.emptyMessages": "No messages in this conversation",
  "chat.copyCode": "Copy",
  "chat.codeCopied": "Copied",
  "chat.openDeepResearch": "View Research Details",
  "chat.downloadFailed": "Download failed",
  "chat.notDownloaded": "Not downloaded",

  // AccountPicker
  "account.title": "Select an account to use",
  "account.recheck": "Recheck accounts",
  "account.noDataTitle": "No local account data found.",
  "account.noDataDesc": "Please click the button below to sign in to Google.",
  "account.autoImportDesc": "The app attempted to auto-import accounts from browser cookies.\nPlease ensure you are logged into Gemini in Chrome, then reopen the app.",
  "account.login": "Sign in with Google",
  "account.waitingLogin": "Waiting for login...",
  "account.diagnostics": "Diagnostics",
  "account.convCount": "{count} convs",
  "account.notSynced": "Not synced",

  // ResearchDetailModal
  "research.defaultTitle": "Research Report",
  "research.charCount": "{count} chars",
  "research.tabProgress": "Research Progress",
  "research.tabReport": "Research Report",

  // App Toasts / Errors
  "app.syncConvFailed": "Failed to sync conversation: {error}",
  "app.searchFailed": "Search failed: {error}",
  "app.copyFailed": "Copy ID failed: {error}",
  "app.deleteAccountConfirm": "Clear Account",
  "app.deleteAccountPrompt": "Are you sure you want to clear all local data for {name}?\nThis operation cannot be undone.",
};

const dictionaries = { en, zh };
export type TranslationKey = keyof typeof zh;

interface TranslationContextValue {
  language: SupportedLanguage;
  setLanguage: (lang: SupportedLanguage) => void;
  t: (key: TranslationKey, params?: Record<string, string | number>) => string;
}

const TranslationContext = createContext<TranslationContextValue | undefined>(undefined);

export function TranslationProvider({ children }: { children: ReactNode }) {
  const [language, setLanguageState] = useState<SupportedLanguage>("zh");

  useEffect(() => {
    const saved = localStorage.getItem("gemini-collector-lang") as SupportedLanguage;
    if (saved === "en" || saved === "zh") {
      setLanguageState(saved);
    } else {
      // Default based on browser/system
      const sysLang = navigator.language.startsWith("zh") ? "zh" : "en";
      setLanguageState(sysLang);
    }
  }, []);

  const setLanguage = (lang: SupportedLanguage) => {
    setLanguageState(lang);
    localStorage.setItem("gemini-collector-lang", lang);
  };

  const t = (key: TranslationKey, params?: Record<string, string | number>) => {
    let str = dictionaries[language][key] || dictionaries["en"][key] || key;
    if (params) {
      for (const [k, v] of Object.entries(params)) {
        str = str.replace(new RegExp(`\\{${k}\\}`, "g"), String(v));
      }
    }
    return str;
  };

  return (
    <TranslationContext.Provider value={{ language, setLanguage, t }}>
      {children}
    </TranslationContext.Provider>
  );
}

export function useTranslation() {
  const context = useContext(TranslationContext);
  if (!context) {
    throw new Error("useTranslation must be used within a TranslationProvider");
  }
  return context;
}
