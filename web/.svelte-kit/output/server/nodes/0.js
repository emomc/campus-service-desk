

export const index = 0;
let component_cache;
export const component = async () => component_cache ??= (await import('../entries/pages/_layout.svelte.js')).default;
export const imports = ["_app/immutable/nodes/0.BRje5lPg.js","_app/immutable/chunks/B0kyYVUG.js"];
export const stylesheets = ["_app/immutable/assets/0.DhDBp7ke.css"];
export const fonts = [];
