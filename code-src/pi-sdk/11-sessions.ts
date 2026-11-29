import { createAgentSession, SessionManager } from "@earendil-works/pi-coding-agent";

// 内存中（无持久化）
const { session: inMemory } = await createAgentSession({
    sessionManager: SessionManager.inMemory(),
});
console.log("内存会话:", inMemory.sessionFile ?? "(none)");
inMemory.dispose();

// 新的持久化会话
const { session: newSession } = await createAgentSession({
    sessionManager: SessionManager.create(process.cwd()),
});
console.log("新会话文件:", newSession.sessionFile);
newSession.dispose();

// 继续最近的会话（如果没有则创建新的）
const { session: continued, modelFallbackMessage } = await createAgentSession({
    sessionManager: SessionManager.continueRecent(process.cwd()),
});
if (modelFallbackMessage) console.log("Note:", modelFallbackMessage);
console.log("继续最近的会话:", continued.sessionFile);
continued.dispose();

// 列出并打开特定会话
const sessions = await SessionManager.list(process.cwd());
console.log(`\nFound ${sessions.length} sessions:`);
for (const info of sessions.slice(0, 3)) {
    console.log(`  ${info.id.slice(0, 8)}... - "${info.firstMessage.slice(0, 30)}..."`);
}

if (sessions.length > 0) {
    const { session: opened } = await createAgentSession({
        sessionManager: SessionManager.open(sessions[0].path),
    });
    console.log(`\nOpened: ${opened.sessionId}`);
    opened.dispose();
}

// 自定义会话目录（无当前工作目录编码）
// const customDir = "/path/to/my-sessions";
// const { session } = await createAgentSession({
//   sessionManager: SessionManager.create(process.cwd(), customDir),
// });
// SessionManager.list(process.cwd(), customDir);
// SessionManager.continueRecent(process.cwd(), customDir);