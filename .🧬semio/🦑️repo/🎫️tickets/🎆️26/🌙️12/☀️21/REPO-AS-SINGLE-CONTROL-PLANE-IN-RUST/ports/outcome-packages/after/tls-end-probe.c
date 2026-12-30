#include <Network/Network.h>
#include <Security/Security.h>
#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>
static nw_connection_t c; static int rounds;
static void next(void){
  nw_connection_receive(c,1,65536,^(dispatch_data_t d,nw_content_context_t x,bool done,nw_error_t e){
    printf("receive bytes=%zu context=%s final=%d complete=%d error=%d/%d\n",d?dispatch_data_get_size(d):0,x?nw_content_context_get_identifier(x):"none",x?nw_content_context_get_is_final(x):-1,done,e?nw_error_get_error_domain(e):0,e?nw_error_get_error_code(e):0);
    if(x&&(done||e)) nw_content_context_foreach_protocol_metadata(x,^(nw_protocol_definition_t def,nw_protocol_metadata_t m){printf("  metadata tls=%d tcp=%d\n",nw_protocol_metadata_is_tls(m),nw_protocol_metadata_is_tcp(m));});
    fflush(stdout); if(++rounds<6&&!e) next();
  });
}
int main(int n,char**a){
  dispatch_queue_t q=dispatch_queue_create("p",0);
  nw_parameters_t p=nw_parameters_create_secure_tcp(^(nw_protocol_options_t o){sec_protocol_options_t s=nw_tls_copy_sec_protocol_options(o);sec_protocol_options_set_verify_block(s,^(sec_protocol_metadata_t m,sec_trust_t t,sec_protocol_verify_complete_t f){f(true);},q);},NW_PARAMETERS_DEFAULT_CONFIGURATION);
  c=nw_connection_create(nw_endpoint_create_host("127.0.0.1",a[1]),p); nw_connection_set_queue(c,q);
  nw_connection_set_state_changed_handler(c,^(nw_connection_state_t s,nw_error_t e){printf("state=%d error=%d/%d\n",s,e?nw_error_get_error_domain(e):0,e?nw_error_get_error_code(e):0);fflush(stdout);
    if(s==nw_connection_state_ready){nw_connection_send(c,dispatch_data_create("GET\n",4,0,DISPATCH_DATA_DESTRUCTOR_DEFAULT),NW_CONNECTION_DEFAULT_MESSAGE_CONTEXT,true,^(nw_error_t x){});next();}});
  nw_connection_start(c); sleep(3); return 0; }
