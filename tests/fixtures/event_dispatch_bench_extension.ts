export default function (ua: any) {
  const noop = async (_event: any, _ctx: any) => {};

  // Event types to benchmark (bd-sas4).
  ua.on("tool_call", noop);
  ua.on("tool_result", noop);
  ua.on("turn_start", noop);
  ua.on("turn_end", noop);
  ua.on("before_agent_start", noop);
  ua.on("input", noop);
  ua.on("context", noop);
  ua.on("resources_discover", noop);
  ua.on("user_bash", noop);
  ua.on("session_before_compact", noop);
  ua.on("session_before_tree", noop);
}
