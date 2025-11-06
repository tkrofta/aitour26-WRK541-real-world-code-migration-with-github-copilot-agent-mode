# Enhanced test suite for Weather API endpoints
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
RESET='\033[0m' # No Color

# Counters for test results
PASSED=0
FAILED=0

test_endpoint() {
    local url=$1
    local expected_status=$2
    local description=$3

    printf "[TEST] %-60s" "${description}"
    actual_status=$(curl -o /dev/null -s -w "%{http_code}" ${url})
    if [ "${actual_status}" -eq "${expected_status}" ]; then
        printf "${GREEN}[PASS]${RESET}\n"
        PASSED=$((PASSED + 1))
    else
        printf "${RED}[FAIL]${RESET}\n\t- Expected: ${expected_status}, Got: ${actual_status}\n"
        FAILED=$((FAILED + 1))
    fi
}

test_response_content() {
    local url=$1
    local expected_content=$2
    local description=$3

    printf "[TEST] %-60s" "${description}"
    actual_content=$(curl -s ${url})
    if echo "${actual_content}" | grep -q "${expected_content}"; then
        printf "${GREEN}[PASS]${RESET}\n"
        PASSED=$((PASSED + 1))
    else
        printf "${RED}[FAIL]${RESET}\n\t- Expected to contain: ${expected_content}\n\t- Got: ${actual_content}\n"
        FAILED=$((FAILED + 1))
    fi
}

echo "${YELLOW}=== Weather API Test Suite ===${RESET}"
echo ""

# Test the root endpoint
echo "${YELLOW}--- Root Endpoint Tests ---${RESET}"
test_endpoint "http://127.0.0.1:8000/" 302 "root endpoint redirect"

# Test the countries endpoint
echo ""
echo "${YELLOW}--- Countries Endpoint Tests ---${RESET}"
test_endpoint "http://127.0.0.1:8000/countries" 200 "countries endpoint status"
test_response_content "http://127.0.0.1:8000/countries" "England" "countries contains England"
test_response_content "http://127.0.0.1:8000/countries" "France" "countries contains France"
test_response_content "http://127.0.0.1:8000/countries" "Spain" "countries contains Spain"

# Test monthly average endpoints for different countries/cities
echo ""
echo "${YELLOW}--- Monthly Average Endpoint Tests ---${RESET}"
test_endpoint "http://127.0.0.1:8000/countries/England/London/January" 200 "England/London/January"
test_endpoint "http://127.0.0.1:8000/countries/France/Paris/June" 200 "France/Paris/June"
test_endpoint "http://127.0.0.1:8000/countries/Germany/Berlin/December" 200 "Germany/Berlin/December"
test_endpoint "http://127.0.0.1:8000/countries/Spain/Seville/July" 200 "Spain/Seville/July"
test_endpoint "http://127.0.0.1:8000/countries/Portugal/Porto/March" 200 "Portugal/Porto/March"
test_endpoint "http://127.0.0.1:8000/countries/Italy/Montepulciano/September" 200 "Italy/Montepulciano/September"
test_endpoint "http://127.0.0.1:8000/countries/Peru/Lima/May" 200 "Peru/Lima/May"

# Test all months for a specific location
echo ""
echo "${YELLOW}--- All Months Test for England/London ---${RESET}"
for month in January February March April May June July August September October November December; do
    test_endpoint "http://127.0.0.1:8000/countries/England/London/$month" 200 "England/London/$month"
done

# Test error cases
echo ""
echo "${YELLOW}--- Error Handling Tests ---${RESET}"
test_endpoint "http://127.0.0.1:8000/countries/InvalidCountry/City/Month" 500 "invalid country"
test_endpoint "http://127.0.0.1:8000/countries/England/InvalidCity/January" 500 "invalid city"
test_endpoint "http://127.0.0.1:8000/countries/England/London/InvalidMonth" 500 "invalid month"

# Test case sensitivity
echo ""
echo "${YELLOW}--- Case Sensitivity Tests ---${RESET}"
test_endpoint "http://127.0.0.1:8000/countries/england/london/january" 500 "lowercase should fail"
test_endpoint "http://127.0.0.1:8000/countries/ENGLAND/LONDON/JANUARY" 500 "uppercase should fail"

# Test response content structure
echo ""
echo "${YELLOW}--- Response Content Tests ---${RESET}"
test_response_content "http://127.0.0.1:8000/countries/England/London/January" '"high"' "response contains high temperature"
test_response_content "http://127.0.0.1:8000/countries/England/London/January" '"low"' "response contains low temperature"

# Test API documentation endpoints
echo ""
echo "${YELLOW}--- API Documentation Tests ---${RESET}"
test_endpoint "http://127.0.0.1:8000/docs" 200 "API documentation"
test_endpoint "http://127.0.0.1:8000/openapi.json" 200 "OpenAPI schema"

# Test summary
echo ""
echo "${YELLOW}=== Test Summary ===${RESET}"
TOTAL=$((PASSED + FAILED))
echo "Total tests: ${TOTAL}"
echo "${GREEN}Passed: ${PASSED}${RESET}"
if [ ${FAILED} -gt 0 ]; then
    echo "${RED}Failed: ${FAILED}${RESET}"
    exit 1
else
    echo "${GREEN}All tests passed!${RESET}"
    exit 0
fi
