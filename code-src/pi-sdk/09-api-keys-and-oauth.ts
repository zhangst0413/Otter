import { createAgentSession, ModelRuntime, SessionManager } from "@earendil-works/pi-coding-agent";

const customRuntime = await ModelRuntime.create({
    authPath: "C:/Users/18664/.pi/agent/auth.json",
    modelsPath: "C:/Users/18664/.pi/agent/models.json",
});
const { session: customAuthSession } = await createAgentSession({
    sessionManager: SessionManager.inMemory(),
    modelRuntime: customRuntime,
});
console.log("使用自定义认证和模型位置的会话");
customAuthSession.dispose();
