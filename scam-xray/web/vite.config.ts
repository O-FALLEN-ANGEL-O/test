import { defineConfig } from 'vite';

export default defineConfig(({ mode }) => ({
  build: {
    target: 'es2022',
    // "single" mode builds one self-contained HTML file for previews.
    assetsInlineLimit: mode === 'single' ? 100_000_000 : 4096,
    cssCodeSplit: mode !== 'single',
    rollupOptions: mode === 'single' ? { output: { inlineDynamicImports: true } } : {},
  },
  server: { proxy: { '/api': 'http://127.0.0.1:8787' } },
}));
