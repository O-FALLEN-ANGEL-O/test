import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import tailwindcss from '@tailwindcss/vite';

export default defineConfig({
  plugins: [react(), tailwindcss()],
  build: {
    target: 'es2020',
    // three.js only ships in the lazily loaded Scene chunk.
    chunkSizeWarningLimit: 1200,
    rollupOptions: {
      output: {
        // '.' rather than Vite's default '-' before the hash: a one-off rename so
        // browsers and Cloudflare stop asking for URLs whose 404 got cached.
        entryFileNames: 'assets/[name].[hash].js',
        chunkFileNames: 'assets/[name].[hash].js',
        assetFileNames: 'assets/[name].[hash][extname]',
      },
    },
  },
});
