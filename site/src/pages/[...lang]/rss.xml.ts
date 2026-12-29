import rss from '@astrojs/rss';
import type { APIContext } from 'astro';
import { series } from '../../series';
import { langPaths, listPosts, type Lang } from '../../site';

export const getStaticPaths = langPaths;

export async function GET({ props, site }: APIContext<{ lang: Lang }>) {
  return rss({
    title: series['wasmtime-internals'].title[props.lang],
    description: series['wasmtime-internals'].description[props.lang],
    site: site!,
    items: (await listPosts(props.lang)).map(({ entry, href }) => ({
      title: entry.data.title,
      description: entry.data.description,
      pubDate: entry.data.date,
      link: href,
    })),
  });
}
