import { defineConfig } from 'astro/config';
import mdx from '@astrojs/mdx';
import sitemap from '@astrojs/sitemap';

export default defineConfig({
  site: 'https://dotcom07.github.io',
  base: '/learn-wasmtime',
  // MDX 5 inherits these two from Astro, but Astro 6.4 leaves them unset.
  integrations: [mdx({ gfm: true, smartypants: true }), sitemap()],
  image: { layout: 'constrained', responsiveStyles: true },
  markdown: {
    shikiConfig: {
      themes: { light: 'github-light', dark: 'github-dark' },
      defaultColor: 'light-dark()',
      transformers: [{
        pre(node) {
          node.properties['data-title'] = this.options.meta?.__raw?.match(/title="([^"]+)"/)?.[1];
        },
      }],
    },
  },
});
