import react from '@vitejs/plugin-react';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: { port: 1420, strictPort: true, watch: { ignored: ['**/target/**', '**/src-tauri/**'] } },
  build: {
    target: 'chrome120',
    chunkSizeWarningLimit: 900,
    rollupOptions: { input: { main: 'index.html', block: 'block.html' } },
  },
  test: { include: ['src/**/*.test.ts'] },
});
