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
    title: t('Learn Wasmtime Internals: Build a WebAssembly Runtime in Rust', 'Wasmtime 소스 코드 분석: Rust로 WebAssembly 런타임 만들기'),
    description: t(
      "In this series, we'll read the Wasmtime source code and build a small WebAssembly runtime, compiler, and virtual machine in Rust. We start with a function of two instructions and implement each feature when a program needs it.",
      'Wasmtime의 소스 코드를 읽으면서 작은 WebAssembly 런타임과 컴파일러, 가상 머신을 Rust로 직접 만들어 봅니다. 명령어 2개짜리 함수에서 시작해서, 프로그램을 실행하는 데 필요한 기능을 하나씩 추가합니다.',
    ),
    groups: [
      {
        title: t('Running a Function', '함수 하나 실행하기'),
        chapters: [
          ch('What Does a WebAssembly Runtime Do?', 'WebAssembly 런타임은 대체 무슨 일을 할까?',
            ['add: run a function of two instructions', 'add: 명령어 2개짜리 함수 실행하기']),
          ch('Reading a .wasm File', '.wasm 파일 읽기',
            ['add: find the function in the binary file', 'add: 바이너리 파일에서 함수 찾아내기']),
          ch('Compiling Wasm to Machine Code', 'Wasm 코드를 기계어로 바꾸기',
            ['mul_add: use the result of one instruction in the next', 'mul_add: 앞 명령어의 결과를 다음 명령어에서 사용하기']),
          ch('Conditional Branches', '조건문',
            ["max: skip the instructions we don't need", 'max: 필요 없는 명령어 건너뛰기']),
          ch('Loops', '반복문',
            ['gcd: jump back and repeat', 'gcd: 되돌아가서 반복하기']),
          ch('Function Calls and the Stack', '함수 호출과 스택',
            ['fib: call a function from itself', 'fib: 자기 자신을 호출하는 함수 실행하기']),
        ],
      },
      {
        title: t('Building the Runtime', '런타임의 뼈대'),
        chapters: [
          ch('Trampolines: Calling Any Wasm Function', '트램펄린: 어떤 함수든 호출하기',
            ['fib, mul_add: call functions with different parameters', 'fib, mul_add: 인자의 개수가 다른 함수 호출하기']),
          ch('VMContext: Where Are Globals Stored?', 'VMContext: 값은 어디에 저장할까?',
            ['counter: keep a value between calls', 'counter: 함수가 끝나도 값을 기억하기']),
          ch('Module and Instance: Compile Once, Run Many Times', 'Module과 Instance: 한 번 컴파일하고 여러 번 실행하기',
            ['counter: run two copies with separate values', 'counter: 같은 프로그램을 두 개 실행해도 값이 섞이지 않게 하기']),
          ch('Store: Who Manages the Instances?', 'Store: 인스턴스는 누가 관리할까?',
            ['counter: free the instances at the right time', 'counter: 인스턴스를 안전하게 해제하기']),
          ch('CodeMemory: When Can We Free Machine Code?', 'CodeMemory: 기계어는 언제 해제할까?',
            ['counter: load it 10,000 times and free the memory', 'counter: 10,000번 불러오고 메모리 해제하기']),
          ch('Imported Functions and Linker', 'import 함수와 Linker',
            ['call_triple: call a Rust function from Wasm', 'call_triple: Wasm에서 Rust 함수 호출하기']),
          ch('Tables and Engine: Comparing Function Types', '테이블과 Engine: 함수의 타입 비교하기',
            ['apply: call a function that is chosen at runtime', 'apply: 실행 중에 정해지는 함수 호출하기']),
        ],
      },
      {
        title: t('Running Safely', '안전하게 실행하기'),
        chapters: [
          ch('Traps: Returning from a Failed Function', '트랩: 오류가 나도 런타임은 죽지 않는다',
            ['div: handle division by zero without crashing the runtime', 'div: 0으로 나누는 오류 처리하기']),
          ch('Linear Memory and Bounds Checks', '선형 메모리와 범위 검사',
            ['sum: read an array and catch out-of-bounds access', 'sum: 배열을 읽고, 범위를 벗어난 접근 막기']),
          ch('Guard Pages: Removing Bounds Checks', '가드 페이지: 범위 검사 없애기',
            ['sum: let the CPU catch out-of-bounds access', 'sum: 범위를 벗어난 접근을 CPU가 찾아내게 하기']),
        ],
      },
      {
        title: t('Compiler: Cranelift', '컴파일러: Cranelift'),
        chapters: [
          ch('CLIF: An Intermediate Representation', 'CLIF: Cranelift의 중간 표현',
            ['sum: translate Wasm into CLIF', 'sum: Wasm 코드를 CLIF로 바꾸기']),
          ch('Optimization', '최적화',
            ['sum: remove unnecessary calculations', 'sum: 불필요한 계산 없애기']),
          ch('Instruction Selection', '명령어 선택',
            ['sum: choose ARM64 instructions for CLIF', 'sum: CLIF에 맞는 ARM64 명령어 고르기']),
          ch('Register Allocation', '레지스터 할당',
            ['sum: keep values in registers instead of the stack', 'sum: 스택 대신 레지스터에 값 저장하기']),
        ],
      },
      {
        title: t('Virtual Machine: Pulley', '가상 머신: Pulley'),
        chapters: [
          ch('Bytecode and an Interpreter', '바이트코드와 인터프리터',
            ['add: run a function without machine code', 'add: 기계어 없이 함수 실행하기']),
          ch('Generating Pulley Bytecode with Cranelift', 'Cranelift로 Pulley 바이트코드 만들기',
            ['fib: reuse the compiler for a virtual machine', 'fib: 같은 컴파일러로 가상 머신의 명령어 만들기']),
          ch('Memory, Traps, and Imported Functions in Pulley', 'Pulley에 메모리, 트랩, import 함수 연결하기',
            ['sum, div, call_triple: get the same results as machine code', 'sum, div, call_triple: 기계어로 실행한 결과와 비교하기']),
          ch('Making the Interpreter Faster', '더 빠른 인터프리터 만들기',
            ['sum: reduce the cost of each instruction', 'sum: 명령어 하나를 실행하는 비용 줄이기']),
        ],
      },
      {
        title: t('Beyond the Core', '확장'),
        chapters: [
          ch('Async Execution and Fibers', '비동기 실행과 파이버(fiber)',
            ['tick: run two programs on one thread', 'tick: 스레드 하나에서 프로그램 두 개 번갈아 실행하기']),
          ch('Instance Allocation and Memory Pooling', '인스턴스를 빠르게 만드는 방법: 메모리 풀',
            ['counter: create 10,000 instances quickly', 'counter: 인스턴스 10,000개 만들기']),
          ch('WASI: Accessing the Operating System from Wasm', 'WASI: Wasm에서 파일을 읽으려면?',
            ['cat: read only the files we allow', 'cat: 허용한 파일만 읽게 하기']),
          ch('Component Model: Passing Strings and Other Types', 'Component Model: 문자열은 어떻게 주고받을까?',
            ['greet: pass a string to a Wasm function', 'greet: Wasm 함수에 문자열 전달하기']),
          ch('GC: Finding References on the Stack', 'GC: 사용하지 않는 객체를 어떻게 찾을까?',
            ['list: free a linked list that is no longer used', 'list: 더 이상 쓰지 않는 연결 리스트 해제하기']),
        ],
      },
      {
        title: t('Final Missions', '최종 미션'),
        chapters: [
          ch('A Calculator That Survives Bad Input', '계산기: 0으로 나눠도 죽지 않게 하기',
            ['calc: read (1 + 2) * 3 and print the result', 'calc: (1 + 2) * 3을 입력받아 계산하기']),
          ch('The Game of Life', '생명 게임: 터미널에 그림 그리기',
            ['life: draw each generation in the terminal', 'life: 한 세대씩 계산해서 터미널에 그리기']),
          ch('An Interpreter on Our Interpreter', '인터프리터 위에서 인터프리터 실행하기',
            ['bf: run a Brainfuck interpreter on Pulley', 'bf: Pulley에서 Brainfuck 인터프리터 실행하기']),
          ch('Running Everything at Once', '모두 동시에 실행하기',
            ['calc, life, bf: take turns on one thread', 'calc, life, bf: 스레드 하나에서 번갈아 실행하기']),
        ],
      },
    ],
  },
} satisfies Record<string, Series>;

export type SeriesId = keyof typeof series;
export const seriesIds = Object.keys(series) as [SeriesId, ...SeriesId[]];
export const chapters = (id: SeriesId): Chapter[] =>
  (series[id] as Series).groups.flatMap((g) => g.chapters);
