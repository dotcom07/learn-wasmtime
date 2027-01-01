import { getCollection, type CollectionEntry } from 'astro:content';
import type { SeriesId } from './series';

export type Lang = 'en' | 'ko';
export const langs: Lang[] = ['en', 'ko'];

export const ui = {
  en: {
    code: 'Code', blog: 'Blog', series: 'Series',
    contents: 'On this page', part: 'Part', draft: 'Draft',
    menu: 'Contents', prev: 'Previous', next: 'Next', planned: 'coming later',
    feed: 'RSS', only: 'Korean only', skip: 'Skip to content',
    categories: { 'computer-systems': 'Computer Systems', 'ai-systems': 'AI Systems', ai: 'Artificial Intelligence' },
  },
  ko: {
    code: '코드', blog: '블로그', series: '시리즈',
    contents: '이 페이지의 내용', part: 'Part', draft: '초안',
    menu: '목차', prev: '이전 글', next: '다음 글', planned: '준비 중',
    feed: 'RSS', only: '영어 글', skip: '본문으로 건너뛰기',
    categories: { 'computer-systems': 'Computer Systems', 'ai-systems': 'AI Systems', ai: 'Artificial Intelligence' },
  },
};

const base = import.meta.env.BASE_URL.replace(/\/$/, '');
export const href = (lang: Lang, path: string) => base + (lang === 'ko' ? '/ko' : '') + path;

/** For the `[...lang]` route segment: English has no prefix. */
export const langPaths = () =>
  langs.map((lang) => ({ params: { lang: lang === 'ko' ? 'ko' : undefined }, props: { lang } }));

export const formatDate = (date: Date, lang: Lang) =>
  date.toLocaleDateString(lang === 'ko' ? 'ko-KR' : 'en-US', {
    year: 'numeric', month: 'long', day: 'numeric', timeZone: 'UTC',
  });

export type Post = { entry: CollectionEntry<'posts'>; slug: string; lang: Lang; href: string };

/** Drafts are visible in `npm run dev` only. */
export async function allPosts(): Promise<Post[]> {
  const entries = await getCollection('posts', (p) => import.meta.env.DEV || !p.data.draft);
  return entries
    .map((entry) => {
      const [slug, lang] = entry.id.split('/') as [string, Lang];
      return { entry, slug, lang, href: href(lang, `/posts/${slug}/`) };
    })
    .sort((a, b) => +b.entry.data.date - +a.entry.data.date);
}

/** One entry per post: the requested language, or the other one if untranslated. */
export async function listPosts(lang: Lang): Promise<Post[]> {
  const all = await allPosts();
  return all.filter((p) => p.lang === lang || !all.some((o) => o.slug === p.slug && o.lang === lang));
}

export const findChapter = (posts: Post[], id: SeriesId, part: number) =>
  posts.find((p) => p.entry.data.series === id && p.entry.data.part === part);
