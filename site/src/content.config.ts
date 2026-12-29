import { defineCollection } from 'astro:content';
import { glob } from 'astro/loaders';
import { z } from 'astro/zod';
import { chapters, seriesIds } from './series';

// One folder per post: posts/<slug>/{en,ko}.md, or .mdx to use components. Images are shared by both.
const posts = defineCollection({
  loader: glob({ pattern: '*/{en,ko}.{md,mdx}', base: './src/content/posts' }),
  schema: z
    .object({
      title: z.string(),
      description: z.string(),
      date: z.coerce.date(),
      category: z.enum(['computer-systems', 'ai-systems', 'ai']),
      series: z.enum(seriesIds).optional(),
      part: z.number().int().positive().optional(),
      draft: z.boolean().default(false),
    })
    .refine((p) => (p.series ? !!p.part && p.part <= chapters(p.series).length : !p.part), {
      message: '`series` and `part` go together, and `part` must be a chapter listed in src/series.ts',
    }),
});

export const collections = { posts };
