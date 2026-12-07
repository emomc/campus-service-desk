

export const index = 2;
let component_cache;
export const component = async () => component_cache ??= (await import('../entries/pages/_page.svelte.js')).default;
export const imports = ["_app/immutable/nodes/2.QIjM-pQA.js","_app/immutable/chunks/B0kyYVUG.js"];
export const stylesheets = ["_app/immutable/assets/2.3OHTBcww.css"];
export const fonts = [];
