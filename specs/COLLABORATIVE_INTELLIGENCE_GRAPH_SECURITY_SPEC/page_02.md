# COLLABORATIVE INTELLIGENCE GRAPH SECURITY SPEC — page 2 of 2

## Integration Points

### With petalTongue (UI)

**Use Case**: Real-time graph editing

**Flow**:
1. User opens graph in editor
2. User modifies node in UI
3. petalTongue calls `graph.authorize_modification`
4. BearDog responds < 10ms
5. petalTongue updates UI based on response
6. If denied, show error + recommendations

**Requirements**:
- < 10ms latency for smooth UX
- Clear error messages for UI display
- Recommendations for fixing denied modifications

### With NestGate (Storage)

**Use Case**: Template storage and retrieval

**Flow**:
1. User saves template in petalTongue
2. NestGate calls `graph.validate_template`
3. BearDog validates and returns result
4. If valid, NestGate stores template
5. On retrieval, NestGate calls `graph.audit_origin`
6. BearDog returns trust score
7. NestGate includes trust score in metadata

**Requirements**:
- Validation before storage (block malicious templates)
- Origin audit on retrieval (inform users of trust level)
- Template signature verification

### With Squirrel (AI)

**Use Case**: AI suggestion validation

**Flow**:
1. Squirrel generates graph improvement suggestion
2. Squirrel calls `graph.authorize_modification` (with AI user context)
3. BearDog validates suggestion safety
4. If authorized, Squirrel provides to user
5. If denied, Squirrel learns from failure
6. Squirrel improves future suggestions

**Requirements**:
- Validate AI suggestions before presenting to users
- Provide learning feedback to Squirrel
- Track AI suggestion success rate

### With Songbird (Discovery)

**Use Case**: Distributed graph validation

**Flow**:
1. Graph spans multiple nodes
2. Songbird coordinates validation
3. BearDog validates on each node
4. Songbird aggregates results
5. Graph deployed if all nodes authorize

**Requirements**:
- Consistent validation across nodes
- Shared threat intelligence
- Coordinated audit trails

### With ToadStool (Compute)

**Use Case**: Resource validation

**Flow**:
1. User creates compute-heavy graph
2. ToadStool estimates resources
3. BearDog validates resource requests are reasonable
4. If suspicious (DoS attempt), BearDog blocks
5. If valid, deployment proceeds

**Requirements**:
- Detect resource abuse attempts
- Validate compute requests
- Coordinate with ToadStool resource planner

### With biomeOS (Orchestration)

**Use Case**: End-to-end security

**Flow**:
1. biomeOS orchestrates deployment
2. Security checkpoints at each stage
3. BearDog validates at each checkpoint
4. Audit trail tracks entire workflow
5. Any failure stops deployment

**Requirements**:
- Integration at all deployment stages
- Complete audit trail
- Failure handling and rollback

---

## Performance Requirements

### Latency

| Method | p50 | p95 | p99 | Max |
|--------|-----|-----|-----|-----|
| `authorize_modification` | < 5ms | < 10ms | < 20ms | < 50ms |
| `validate_template` | < 20ms | < 50ms | < 100ms | < 200ms |
| `audit_origin` | < 50ms | < 100ms | < 200ms | < 500ms |

### Throughput

| Method | Target | Sustained |
|--------|--------|-----------|
| `authorize_modification` | 10,000+ req/sec | 5,000 req/sec (1 hour) |
| `validate_template` | 5,000+ req/sec | 2,500 req/sec (1 hour) |
| `audit_origin` | 2,000+ req/sec | 1,000 req/sec (1 hour) |

### Concurrency

| Method | Concurrent Requests |
|--------|---------------------|
| `authorize_modification` | 1,000 |
| `validate_template` | 500 |
| `audit_origin` | 200 |

### Resource Usage

- **Memory**: < 500MB for graph security module
- **CPU**: < 20% at sustained load
- **Disk I/O**: < 10MB/sec for audit trails
- **Network**: Unix sockets (negligible overhead)

### Availability

- **Uptime**: 99.9% (8.76 hours downtime/year)
- **MTTR**: < 5 minutes
- **Graceful degradation**: Continue with cached trust scores if NestGate unavailable

---

## Appendix

### Environment Variables

```bash
# Graph security configuration
BEARDOG_GRAPH_SECURITY_ENABLED=true

# Threat detection
BEARDOG_GRAPH_THREAT_DB_PATH=/var/lib/beardog/threat_patterns.db
BEARDOG_GRAPH_ANOMALY_THRESHOLD=0.8

# Performance tuning
BEARDOG_GRAPH_MAX_NODES=1000
BEARDOG_GRAPH_MAX_EDGES=5000
BEARDOG_GRAPH_VALIDATION_TIMEOUT_MS=5000

# Audit trail
BEARDOG_GRAPH_AUDIT_ENABLED=true
BEARDOG_GRAPH_AUDIT_PATH=/var/lib/beardog/graph_audit.db

# Signature verification
BEARDOG_GRAPH_REQUIRE_SIGNATURES=true  # For community templates
BEARDOG_GRAPH_SIGNATURE_CACHE_SIZE=1000
```

### Metrics

```rust
// Prometheus metrics exposed
beardog_graph_authorization_total{result="authorized|denied"}
beardog_graph_authorization_duration_seconds{quantile="0.5|0.95|0.99"}
beardog_graph_validation_total{result="valid|invalid"}
beardog_graph_validation_duration_seconds{quantile="0.5|0.95|0.99"}
beardog_graph_audit_total
beardog_graph_audit_duration_seconds{quantile="0.5|0.95|0.99"}
beardog_graph_threats_detected_total{category="code_injection|privilege|..."}
beardog_graph_trust_scores{quantile="0.5|0.95|0.99"}
```

### Error Handling

All errors follow JSON-RPC 2.0 standard with additional BearDog context:

```json
{
  "jsonrpc": "2.0",
  "error": {
    "code": -32603,
    "message": "Internal error",
    "data": {
      "category": "hsm_failure",
      "details": "HSM connection timeout",
      "retry_after": 1000,
      "recommendation": "Retry request after 1 second"
    }
  },
  "id": 1
}
```

### Security Best Practices

1. **Always validate templates before deployment**
2. **Require signatures for community templates**
3. **Check audit results for template trust scores**
4. **Monitor authorization denial rates** (spike = potential attack)
5. **Review audit trails regularly**
6. **Update threat pattern database weekly**
7. **Implement rate limiting on client side**
8. **Use secure Unix socket permissions** (0600)

---

**Document Version**: 1.0.0  
**Last Updated**: January 11, 2026  
**Status**: Committed - Implementation Starting Jan 13, 2026  
**Timeline**: 2 weeks  
**Contact**: BearDog Team (#collaborative-intelligence)

