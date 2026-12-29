// Chapter numbers come from the order below. A chapter becomes a link once a
// post with the same `series` and `part` is published.
type Text = { en: string; ko: string };
export type Chapter = Text & { topics?: Text[] };
export type Series = {
  title: Text;
  description: Text;
  groups: { title?: Text; chapters: Chapter[] }[];
};

const t = (en: string, ko: string): Text => ({ en, ko });
const ch = (en: string, ko: string, ...topics: [string, string][]): Chapter => ({
  en,
  ko,
  topics: topics.map(([e, k]) => t(e, k)),
});

export const series = {
  'wasmtime-internals': {
    title: t('Wasmtime Internals: A Source Code Deep Dive', 'Wasmtime 소스 코드 파헤치기'),
    description: t(
      "In this series, we'll read the Wasmtime source code and build a small runtime, compiler, and virtual machine of our own. We start with a function of two instructions and implement each feature when a program needs it.",
      'Wasmtime의 소스 코드를 읽으면서 작은 런타임과 컴파일러, 가상 머신을 직접 만들어 봅니다. 명령어 2개짜리 함수에서 시작해서, 프로그램을 실행하는 데 필요한 기능을 하나씩 추가합니다.',
    ),
    groups: [
      {
        title: t('Overview', '전체 구조'),
        chapters: [
          ch('What Does a WebAssembly Runtime Do?', 'WebAssembly 런타임은 대체 무슨 일을 할까?',
            ['add: run a function of two instructions', 'add: 명령어 2개짜리 함수 실행하기']),
          ch('From Wasm to Machine Code: The Architecture of Wasmtime', 'Wasm 코드는 어떻게 기계어가 될까?',
            ['mul_add: read a .wasm file and generate machine code', 'mul_add: .wasm 파일을 읽어서 기계어 만들기']),
        ],
      },
      {
        title: t('Runtime', '런타임'),
        chapters: [
          ch('Engine, Module, Store, and Instance', 'Engine, Module, Store, Instance는 왜 나뉘어 있을까?',
            ['counter: run two copies of a program with separate values', 'counter: 같은 프로그램을 두 개 실행해도 값이 섞이지 않게 하기']),
          ch('Loading Compiled Code into Memory', '컴파일한 코드를 메모리에 올리기',
            ['counter: load it 10,000 times and free the memory', 'counter: 10,000번 불러오고 메모리 해제하기']),
          ch('What Happens When You Call a Wasm Function?', 'Wasm 함수를 호출하면 무슨 일이 일어날까?',
            ['fib: branches, recursive calls, and functions of any signature', 'fib: 조건문과 재귀 호출, 여러 가지 함수 호출하기']),
          ch('VMContext and the Wasm Calling Convention', 'VMContext와 Wasm 함수의 호출 규약',
            ['apply: call a function that is chosen at runtime', 'apply: 실행 중에 정해지는 함수 호출하기']),
          ch('Linear Memory, Bounds Checks, and Guard Pages', '선형 메모리와 가드 페이지',
            ['sum: read an array and catch out-of-bounds access', 'sum: 배열을 읽고, 범위를 벗어난 접근 막기']),
          ch('Traps and Stack Unwinding', '트랩: 오류가 나도 런타임은 죽지 않는다',
            ['div: handle division by zero without crashing the runtime', 'div: 0으로 나누는 오류 처리하기']),
        ],
      },
      {
        title: t('Running Many Programs', '여러 프로그램 실행하기'),
        chapters: [
          ch('Async Execution, Fibers, and Stack Switching', '비동기 실행과 파이버(fiber)',
            ['tick: run two programs on one thread', 'tick: 스레드 하나에서 프로그램 두 개 번갈아 실행하기']),
          ch('Instance Allocation and Memory Pooling', '인스턴스를 빠르게 만드는 방법: 메모리 풀',
            ['counter: create 10,000 instances quickly', 'counter: 인스턴스 10,000개 만들기']),
        ],
      },
      {
        title: t('Compiler: Cranelift', '컴파일러: Cranelift'),
        chapters: [
          ch('Inside Cranelift: From Wasm to CLIF', 'Cranelift는 Wasm 코드를 어떻게 컴파일할까?',
            ['sum: translate Wasm into an intermediate representation', 'sum: Wasm 코드를 중간 표현(CLIF)으로 바꾸기']),
          ch('Optimization and Code Generation in Cranelift', 'Cranelift의 최적화와 기계어 생성',
            ['sum: generate faster machine code', 'sum: 더 빠른 기계어 만들기']),
        ],
      },
      {
        title: t('Virtual Machine: Pulley', '가상 머신: Pulley'),
        chapters: [
          ch('Inside Pulley: A Register-Based Virtual Machine', 'Pulley: 기계어 없이 Wasm 실행하기',
            ['All programs: run them with an interpreter', '지금까지의 프로그램을 모두 인터프리터로 실행하기']),
        ],
      },
      {
        title: t('WASI, Component Model, and GC', 'WASI, Component Model, GC'),
        chapters: [
          ch('WASI: Accessing the Operating System from Wasm', 'WASI: Wasm에서 파일을 읽으려면?',
            ['cat: read only the files we allow', 'cat: 허용한 파일만 읽게 하기']),
          ch('Component Model: Passing Strings and Other Types', 'Component Model: 문자열은 어떻게 주고받을까?',
            ['greet: pass a string to a Wasm function', 'greet: Wasm 함수에 문자열 전달하기']),
          ch('GC: Finding References on the Stack', 'GC: 사용하지 않는 객체를 어떻게 찾을까?',
            ['list: free a linked list that is no longer used', 'list: 더 이상 쓰지 않는 연결 리스트 해제하기']),
        ],
      },
    ],
  },
} satisfies Record<string, Series>;

export type SeriesId = keyof typeof series;
export const seriesIds = Object.keys(series) as [SeriesId, ...SeriesId[]];
export const chapters = (id: SeriesId): Chapter[] =>
  (series[id] as Series).groups.flatMap((g) => g.chapters);
