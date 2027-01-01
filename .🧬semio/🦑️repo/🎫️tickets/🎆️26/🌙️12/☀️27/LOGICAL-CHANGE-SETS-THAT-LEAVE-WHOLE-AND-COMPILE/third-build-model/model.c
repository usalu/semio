#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <fcntl.h>
#include <unistd.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <mach/mach.h>
#include <mach/mach_time.h>
#include <malloc/malloc.h>
#define FILL 9
static double now(void){static mach_timebase_info_data_t t;if(!t.denom)mach_timebase_info(&t);return mach_absolute_time()*1e-9*t.numer/t.denom;}
static double foot(void){task_vm_info_data_t i;mach_msg_type_number_t c=TASK_VM_INFO_COUNT;task_info(mach_task_self(),TASK_VM_INFO,(task_info_t)&i,&c);return i.phys_footprint/1e6;}
static void *xm(size_t n){void*p=malloc(n?n:1);if(!p)abort();if(foot()>1990&&0)abort();return p;}
typedef struct{uint8_t op,cl;uint16_t pl,sl;const char*p,*c,*s;}Row;
static Row*R;static uint32_t N;
static void load(const char*f){int fd=open(f,O_RDONLY);struct stat st;fstat(fd,&st);const char*m=mmap(0,st.st_size,PROT_READ,MAP_PRIVATE,fd,0);R=xm(1500000*sizeof(Row));size_t at=0;while(at<(size_t)st.st_size){Row*r=&R[N++];r->op=m[at];r->cl=m[at+1];memcpy(&r->pl,m+at+2,2);memcpy(&r->sl,m+at+4,2);at+=6;r->p=m+at;at+=r->pl;r->c=m+at;at+=r->cl;r->s=m+at;at+=r->sl;}}
typedef struct{char*p;size_t cap,len;}Str;
static Str str(const char*s,size_t n){Str r={0,n,n};if(n){r.p=xm(n);memcpy(r.p,s,n);}return r;}
static void hex32(const char*s,uint8_t*o){for(int i=0;i<32;i++){int a=s[2*i],b=s[2*i+1];a=a<='9'?a-'0':a-'a'+10;b=b<='9'?b-'0':b-'a'+10;o[i]=a*16+b;}}
static int bcmpv(const char*a,size_t al,const char*b,size_t bl){int c=memcmp(a,b,al<bl?al:bl);return c?c:(al>bl)-(al<bl);}
typedef struct{Str hlc;uint8_t tag,exe;Str text;uint64_t bytes;double mtime;uint64_t some;double seen;uint8_t unv;}Known;
typedef struct{Str hlc;uint8_t tag,exe;Str text;uint64_t bytes;}Entry;
typedef struct{char*p;size_t len;}Arc;
typedef struct{Arc hlc;union{struct{uint8_t sha[32];uint64_t bytes;}put;struct{Str t;}link;};uint8_t tag,exe;}AEntry;
typedef struct{AEntry e;double mtime;uint64_t some;double seen;uint8_t unv;}AKnown;
static Arc arc(const char*s,size_t n){char*p=xm(16+n);((uint64_t*)p)[0]=1;((uint64_t*)p)[1]=1;memcpy(p+16,s,n);Arc a={p+16,n};return a;}
typedef struct Node{uint64_t parent;uint16_t n,idx;uint16_t level;char body[];}Node;
typedef struct{Node*root;Node**leaf;uint32_t leaves;size_t ks,vs;}Tree;
static void key_of(Tree*t,Node*x,int i,const char**p,size_t*l){if(t->ks==24){Str*k=(Str*)(x->body+11*t->vs)+i;*p=k->p;*l=k->len;}else{Arc*k=(Arc*)(x->body+11*t->vs)+i;*p=k->p;*l=k->len;}}
static void build_tree(Tree*t){t->leaves=(N+FILL-1)/FILL;t->leaf=xm(t->leaves*8);for(uint32_t i=0;i<t->leaves;i++){Node*x=xm(16+11*t->vs+11*t->ks);x->level=0;x->n=0;t->leaf[i]=x;}}
typedef struct{Node h;}X;
static void finish_tree(Tree*t){uint32_t n=t->leaves;Node**cur=xm(n*8);memcpy(cur,t->leaf,n*8);char**sp=xm(n*8);size_t*sl=xm(n*8);for(uint32_t i=0;i<n;i++){const char*p;key_of(t,cur[i],0,&p,&sl[i]);sp[i]=(char*)p;}int level=1;while(n>1){uint32_t m=(n+FILL)/(FILL+1);for(uint32_t i=0;i<m;i++){Node*x=xm(16+11*t->vs+11*t->ks+12*8);uint32_t from=i*(FILL+1),to=from+FILL+1<n?from+FILL+1:n;x->level=level;x->n=to-from-1;Node**ch=(Node**)(x->body+11*t->vs+11*t->ks);for(uint32_t j=from;j<to;j++){ch[j-from]=cur[j];if(j>from){if(t->ks==24){Str*k=(Str*)(x->body+11*t->vs)+(j-from-1);k->p=sp[j];k->len=sl[j];}else{Arc*k=(Arc*)(x->body+11*t->vs)+(j-from-1);k->p=sp[j];k->len=sl[j];}}}cur[i]=x;sp[i]=sp[from];sl[i]=sl[from];}n=m;level++;}t->root=cur[0];free(cur);free(sp);free(sl);}
static void*tree_get(Tree*t,const char*q,size_t ql){Node*x=t->root;for(;;){int i=0,c=1;for(;i<x->n;i++){const char*p;size_t l;key_of(t,x,i,&p,&l);c=bcmpv(q,ql,p,l);if(c<=0)break;}if(!x->level)return x->body+i*t->vs;if(i<x->n&&c==0)i++;x=((Node**)(x->body+11*t->vs+11*t->ks))[i];}}
#define ROTL(x,b) (uint64_t)(((x)<<(b))|((x)>>(64-(b))))
#define SIP do{v0+=v1;v1=ROTL(v1,13);v1^=v0;v0=ROTL(v0,32);v2+=v3;v3=ROTL(v3,16);v3^=v2;v0+=v3;v3=ROTL(v3,21);v3^=v0;v2+=v1;v1=ROTL(v1,17);v1^=v2;v2=ROTL(v2,32);}while(0)
static uint64_t sip(const char*d,size_t len){uint64_t v0=0x736f6d6570736575ULL^0x1234,v1=0x646f72616e646f6dULL^0x5678,v2=0x6c7967656e657261ULL^0x1234,v3=0x7465646279746573ULL^0x5678,m;size_t i=0;for(;i+8<=len;i+=8){memcpy(&m,d+i,8);v3^=m;SIP;v0^=m;}m=0;memcpy(&m,d+i,len-i);m|=(uint64_t)(len+1)<<56;v3^=m;SIP;v0^=m;v2^=0xff;SIP;SIP;SIP;return v0^v1^v2^v3;}
typedef struct{uint8_t*ctrl;char*slot;size_t cap,w,ks;}Map;
static Map map_new(size_t items,size_t w,size_t ks){size_t c=4;while(c*7/8<items)c*=2;Map m={xm(c+16),0,c,w,ks};char*a=xm(c*w+c+16);m.slot=a;free(m.ctrl);m.ctrl=(uint8_t*)a+c*w;memset(m.ctrl,0,c+16);return m;}
static void*map_slot(Map*m,const char*k,size_t l,int add){uint64_t h=sip(k,l);size_t i=h&(m->cap-1);uint8_t tag=0x80|(h>>57);while(m->ctrl[i]){if(m->ctrl[i]==tag){char*s=m->slot+i*m->w;const char*p;size_t n;if(m->ks==24){p=((Str*)s)->p;n=((Str*)s)->len;}else{p=((Arc*)s)->p;n=((Arc*)s)->len;}if(n==l&&!memcmp(p,k,l))return s;}i=(i+1)&(m->cap-1);}if(!add)return 0;m->ctrl[i]=tag;return m->slot+i*m->w;}
static Tree T;static Map M;
static void fill_entry(Entry*e,Row*r){e->hlc=str(r->c,r->cl);e->tag=r->op;e->exe=0;e->bytes=r->sl;e->text=str(r->s,r->sl);}
static void today(void){T.ks=24;T.vs=sizeof(Known);build_tree(&T);for(uint32_t i=0;i<N;i++){Row*r=&R[i];Node*x=T.leaf[i/FILL];int j=x->n++;((Str*)(x->body+11*T.vs))[j]=str(r->p,r->pl);Known*k=(Known*)x->body+j;fill_entry((Entry*)k,r);k->mtime=1;k->some=1;k->seen=5000;k->unv=0;}finish_tree(&T);M=map_new(N,24+sizeof(Entry),24);for(uint32_t i=0;i<N;i++){Row*r=&R[i];char*s=map_slot(&M,r->p,r->pl,1);*(Str*)s=str(r->p,r->pl);fill_entry((Entry*)(s+24),r);}}
static void afill(AEntry*e,Row*r,Arc hlc){e->hlc=hlc;e->tag=r->op;e->exe=0;if(r->op==0&&r->sl==64){hex32(r->s,e->put.sha);e->put.bytes=1;}else if(r->op==2)e->link.t=str(r->s,r->sl);}
static void design_a(void){T.ks=16;T.vs=sizeof(AKnown);build_tree(&T);M=map_new(N,16+sizeof(AEntry),16);for(uint32_t i=0;i<N;i++){Row*r=&R[i];Arc p=arc(r->p,r->pl),h=arc(r->c,r->cl);Node*x=T.leaf[i/FILL];int j=x->n++;((Arc*)(x->body+11*T.vs))[j]=p;AKnown*k=(AKnown*)x->body+j;afill(&k->e,r,h);k->mtime=1;k->some=1;k->seen=5000;k->unv=0;char*s=map_slot(&M,r->p,r->pl,1);*(Arc*)s=p;afill((AEntry*)(s+16),r,h);}finish_tree(&T);}
typedef struct{uint8_t*flags;double*ms;uint32_t*counter;uint16_t*origin;double*bytes;uint8_t*sha;double*mtime,*seen;}Table;
static struct{char**pages;size_t used,np;double*starts;uint16_t*lengths;uint32_t*hashes,*folded;int32_t*slots;size_t ns;uint32_t count;char origins[64][16];int no;}B;
static Table F,Q;static uint32_t*order;
static uint32_t fnv(const char*p,size_t n){uint32_t h=2166136261u;for(size_t i=0;i<n;i++)h=(h^(uint8_t)p[i])*16777619u;return h;}
static void table(Table*t,size_t n,int local){size_t r=n+n/2;
#define COL(f,w) t->f=xm(r*(w));memset(t->f,0,n*(w));
COL(flags,1)COL(ms,8)COL(counter,4)COL(origin,2)COL(bytes,8)COL(sha,32)if(local){COL(mtime,8)COL(seen,8)}}
static int find(const char*p,size_t l){uint32_t h=fnv(p,l);size_t i=h&(B.ns-1);while(B.slots[i]){uint32_t id=B.slots[i]-1;if(B.hashes[id]==h&&B.lengths[id]==l&&!memcmp(B.pages[(size_t)B.starts[id]>>20]+((size_t)B.starts[id]&0xfffff),p,l))return id;i=(i+1)&(B.ns-1);}return -1;}
static void put_row(Table*t,uint32_t id,Row*r,int local){const char*c=r->c;uint64_t ms=0;uint32_t n=0;for(int i=0;i<13;i++)ms=ms*10+c[i]-'0';for(int i=14;i<20;i++)n=n*10+c[i]-'0';char o[16]={0};int ol=r->cl-21;memcpy(o,c+21,ol<15?ol:15);int k=0;for(;k<B.no;k++)if(!strcmp(B.origins[k],o))break;if(k==B.no)strcpy(B.origins[B.no++],o);t->flags[id]=1|(r->op==0?2:r->op==1?4:6)|48;t->ms[id]=ms;t->counter[id]=n;t->origin[id]=k;t->bytes[id]=1;if(r->op==0&&r->sl==64)hex32(r->s,t->sha+32*(size_t)id);if(local){t->mtime[id]=1;t->seen[id]=5000;}}
static void design_b(void){B.ns=2048;while(B.ns<N*2+2)B.ns*=2;B.slots=xm(B.ns*4);memset(B.slots,0,B.ns*4);size_t cap=1<<21;B.starts=xm(cap*8);B.lengths=xm(cap*2);B.hashes=xm(cap*4);B.folded=xm(cap*4);B.pages=xm(1024*8);B.used=1<<20;table(&F,N,1);table(&Q,N,0);order=xm(N*4);for(uint32_t i=0;i<N;i++){Row*r=&R[i];if(B.used+r->pl>(1<<20)){B.pages[B.np++]=xm(1<<20);B.used=0;}memcpy(B.pages[B.np-1]+B.used,r->p,r->pl);B.starts[i]=((B.np-1)<<20)+B.used;B.lengths[i]=r->pl;B.hashes[i]=fnv(r->p,r->pl);B.folded[i]=B.hashes[i];B.used+=r->pl;size_t s=B.hashes[i]&(B.ns-1);while(B.slots[s])s=(s+1)&(B.ns-1);B.slots[s]=i+1;put_row(&F,i,r,1);put_row(&Q,i,r,0);order[i]=i;}B.count=N;}
static void*keep[8000000];
static Map full(size_t n,size_t w){Map m=map_new(n,w,24);memset(m.slot,1,m.cap*m.w);return m;}
static void side(int compact){size_t live=0,files=0;for(uint32_t i=0;i<N;i++){if(R[i].op!=1)live++;if(R[i].op==0)files++;}
if(!compact){full(live,32);full(live,104);full(live,48);
for(uint32_t i=0;i<N;i++){Row*r=&R[i];if(r->op==1)continue;str(r->p,r->pl);str(r->p,r->pl);str(r->s,r->sl);str(r->p,r->pl);str(r->p,r->pl);}
full(560545,24);for(uint32_t i=0,n=0;n<560545;i=(i+1)%N)if(R[i].op==0){str(R[i].s,64);n++;}
full(100000,56);full(100000,48);full(100000,80);for(uint32_t i=0;i<100000;i++){Row*r=&R[(uint64_t)i*13%N];str(r->p,r->pl);str(r->p,64);xm(4*24);str(r->p,r->pl);str(r->p,64);str(r->p,r->pl);str(r->p,24);xm(2*24);str(r->p,64);str(r->p,64);}}
else{void*v=xm(N/8);memset(v,1,N/8);void*sh=xm(560545*32);memset(sh,1,560545*32);for(int k=0;k<3;k++){void*m=xm((size_t)262144*(k==2?72:40));memset(m,1,(size_t)262144*(k==2?72:40));}}}
static void stats(const char*);
static void churn(int mode){srand(7);if(mode<3){for(int k=0;k<300000;k++){uint32_t i=(((uint64_t)rand()<<16)^rand())%N;Row*r=&R[i];Node*x=T.leaf[i/FILL];Row*v=&R[(i+1)%N];if(mode==1){Known*kn=(Known*)x->body+i%FILL;char*s=map_slot(&M,r->p,r->pl,0);Entry*e=(Entry*)(s+24);free(e->hlc.p);free(kn->hlc.p);kn->hlc=str(v->c,v->cl);e->hlc=str(v->c,v->cl);if(e->text.p){free(e->text.p);free(kn->text.p);kn->text=str(r->s,r->sl);e->text=str(r->s,r->sl);}}else{AKnown*kn=(AKnown*)x->body+i%FILL;AEntry*e=(AEntry*)((char*)map_slot(&M,r->p,r->pl,0)+16);free(kn->e.hlc.p-16);kn->e.hlc=e->hlc=arc(v->c,v->cl);}}
stats("after updates");}
if(mode==1){size_t n=0;for(uint32_t i=0;i<N;i++){void*a=xm(R[i].pl),*c=xm(24),*d=R[i].sl?xm(R[i].sl):0;memcpy(a,R[i].p,R[i].pl);memset(c,1,24);if(d)memset(d,1,R[i].sl);keep[n++]=a;keep[n++]=c;if(d)keep[n++]=d;}stats("old-save peak");for(size_t i=0;i<n;i++)free(keep[i]);stats("old save freed");}
size_t big[4]={(size_t)N*100,(size_t)N*71,(size_t)N*55,(size_t)N*150};void*p[4];for(int k=0;k<4;k++){p[k]=xm(big[k]);memset(p[k],1,big[k]);}stats("new-save peak");for(int k=0;k<4;k++)free(p[k]);}
static void stats(const char*what){malloc_statistics_t s;malloc_zone_statistics(0,&s);printf("%-14s footprint %6.0f MB  pieces %9u  in_use %6.0f MB  allocated %6.0f MB\n",what,foot(),s.blocks_in_use,s.size_in_use/1e6,s.size_allocated/1e6);fflush(stdout);}
static void timing(int mode){uint32_t Qn=1000000;char*buf=xm((size_t)Qn*420);uint32_t*off=xm(Qn*4),*len=xm(Qn*4);size_t at=0;srand(3);for(uint32_t i=0;i<Qn;i++){Row*r=&R[(((uint64_t)rand()<<16)^rand())%N];off[i]=at;len[i]=r->pl;memcpy(buf+at,r->p,r->pl);at+=r->pl;}
volatile uint64_t sink=0;char text[200];double t;
for(int rep=0;rep<2;rep++){
if(mode<3){t=now();for(uint32_t i=0;i<Qn;i++){if(mode==1){Known*k=tree_get(&T,buf+off[i],len[i]);sink+=k->hlc.p[0];}else{AKnown*k=tree_get(&T,buf+off[i],len[i]);sink+=k->e.hlc.p[0];}}printf("lookup files    %6.0f ns\n",(now()-t)*1e9/Qn);
t=now();for(uint32_t i=0;i<Qn;i++){char*s=map_slot(&M,buf+off[i],len[i],0);sink+=mode==1?((Entry*)(s+24))->hlc.p[0]:((AEntry*)(s+16))->hlc.p[0];}printf("lookup manifest %6.0f ns\n",(now()-t)*1e9/Qn);
t=now();for(uint32_t n=0;n<T.leaves;n++){Node*x=T.leaf[n];for(int j=0;j<x->n;j++){const char*p;size_t l;key_of(&T,x,j,&p,&l);sink+=p[l-1];if(mode==1){Known*k=(Known*)x->body+j;sink+=k->hlc.p[0]+(k->text.p?k->text.p[0]:0);}else{AKnown*k=(AKnown*)x->body+j;sink+=k->e.hlc.p[0]+k->e.put.sha[0];}}}printf("walk in order   %6.0f ms\n",(now()-t)*1e3);}
else{for(int m=0;m<2;m++){Table*tb=m?&Q:&F;t=now();for(uint32_t i=0;i<Qn;i++){int id=find(buf+off[i],len[i]);sink+=(uint64_t)tb->ms[id]+tb->flags[id]+tb->sha[32*(size_t)id]+tb->counter[id]+tb->origin[id];}printf("lookup %-8s %6.0f ns\n",m?"manifest":"files",(now()-t)*1e9/Qn);}
t=now();for(uint32_t i=0;i<Qn;i++){int id=find(buf+off[i],len[i]);snprintf(text,sizeof text,"%013llu-%06u-%s",(unsigned long long)F.ms[id],F.counter[id],B.origins[F.origin[id]]);for(int j=0;j<32;j++){static const char*h="0123456789abcdef";text[60+2*j]=h[F.sha[32*(size_t)id+j]>>4];text[61+2*j]=h[F.sha[32*(size_t)id+j]&15];}sink+=text[0]+text[61];}printf("lookup + texts  %6.0f ns\n",(now()-t)*1e9/Qn);
for(int shuffled=0;shuffled<2;shuffled++){if(shuffled){for(uint32_t i=N-1;i>0;i--){uint32_t j=(((uint64_t)rand()<<16)^rand())%(i+1),x=order[i];order[i]=order[j];order[j]=x;}}t=now();for(uint32_t k=0;k<N;k++){uint32_t id=order[k];const char*p=B.pages[(size_t)B.starts[id]>>20]+((size_t)B.starts[id]&0xfffff);sink+=p[B.lengths[id]-1]+F.flags[id]+(uint64_t)F.ms[id]+F.sha[32*(size_t)id];}printf("walk %s %6.0f ms\n",shuffled?"ids scattered":"in order     ",(now()-t)*1e3);}
for(uint32_t i=0;i<N;i++)order[i]=i;}}}
int main(int c,char**v){load(v[1]);int mode=atoi(v[2]),sd=atoi(v[3]);printf("== mode %d side %d rows %u\n",mode,sd,N);stats("input only");
if(mode==1)today();else if(mode==2)design_a();else design_b();stats("register");
if(sd){side(sd==2);stats(sd==1?"side today":"side compact");}
churn(mode);stats("save freed");sleep(3);stats("3 s later");if(!sd)timing(mode);return 0;}
