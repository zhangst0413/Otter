import { createAgentSession, SessionManager } from "@earendil-works/pi-coding-agent";

// 只读模式（不启用 edit / write，模型无法修改文件）
const { session: readOnlySession } = await createAgentSession({
    tools: ["read", "grep", "find", "ls"],
    sessionManager: SessionManager.inMemory(),
});
console.log("已创建只读会话（read/grep/find/ls）");
readOnlySession.dispose();

// 自选工具组合（这里只给 read + bash + grep）
const { session: customToolsSession } = await createAgentSession({
    tools: ["read", "bash", "grep"],
    sessionManager: SessionManager.inMemory(),
});
console.log("已创建自定义工具组合的会话（read/bash/grep）");
customToolsSession.dispose();

// 指定自定义工作目录
const customCwd = "./"; // 注意：须为已存在的目录，否则工具调用会失败
const { session: customCwdSession } = await createAgentSession({
    cwd: customCwd,
    tools: ["read", "bash", "edit", "write"], // 默认的四个内置工具，可读写文件
    sessionManager: SessionManager.inMemory(customCwd),
});
console.log("已创建使用自定义工作目录的会话");
customCwdSession.dispose();

// 或者：在自定义工作目录下只启用特定工具
const { session: specificToolsSession } = await createAgentSession({
    cwd: customCwd,
    tools: ["read", "bash", "grep"],
    sessionManager: SessionManager.inMemory(customCwd),
});
console.log("已创建「自定义工作目录 + 指定工具」的会话");
specificToolsSession.dispose();
